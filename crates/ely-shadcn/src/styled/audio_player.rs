//! 0231 AudioPlayer: a deck that streams its source; the waveform grows in bar by bar and fills vermilion as it plays, a drag across it seeks, transport keys and a loop key below (reference image 4 transport keys and tape counters, image 9 level bars).

use std::{cell::RefCell, rc::Rc, time::Duration};

use nsh_base::SliderValue;
use nsh_core::{
    PointerEvents, TransformKind,
    audio::{AudioEvent, PlayerSettings},
    prelude::*,
};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::state_transition,
    styled::{
        icon::{IconGlyph, icon},
        icon_button::{IconButtonVariant, icon_button},
        scrubber::clock,
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of an [`AudioPlayer`]; `deck` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AudioPlayerVariant {
    /// Title, waveform, times and the transport row.
    #[default]
    Deck,
    /// One row: the play key, the title over the waveform, the time.
    Strip,
}

/// The props of [`AudioPlayer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AudioPlayerProps {
    /// The file or stream: a bundled asset, a relative path, `file:` or `http(s)`.
    pub src: Prop<SharedString>,
    /// The track's name.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The line under it: where it comes from.
    #[prop(default)]
    pub source: Prop<SharedString>,
    /// The waveform: one peak per bar, 0 to 1.
    #[prop(default)]
    pub peaks: Prop<Vec<f64>>,
    /// What screen readers say: play, pause, previous, next, the waveform, elapsed, remaining, loop on, loop off.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AudioPlayerVariant>,
}

/// What an [`AudioPlayer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AudioPlayerEvent {
    /// It started (true) or paused.
    #[args(playing)]
    Play(bool),
    /// The previous key.
    Previous,
    /// The next key.
    Next,
    /// It played to its end.
    Ended,
}

/// The player of the current source; replaced and closed when the source changes.
type Deck = Rc<RefCell<Option<Rc<RefCell<nsh_core::prelude::AudioPlayer>>>>>;

/// Runs `act` on the current player.
fn with(deck: &Deck, act: impl FnOnce(&nsh_core::prelude::AudioPlayer)) {
    if let Some(player) = deck.borrow().as_ref() {
        act(&player.borrow());
    }
}

/// Opens a player of `src`, closing the one before, and follows its events.
fn open(deck: &Deck, src: &str, looped: bool, state: (Signal<bool>, Signal<f64>, Signal<f64>), cx: Scope<AudioPlayerEvent>) {
    let (playing, position, length) = state;
    if let Some(old) = deck.borrow_mut().take() {
        old.borrow().close();
    }
    let mut settings = PlayerSettings::default();
    settings.looped = looped;
    let player = Rc::new(RefCell::new(nsh_core::prelude::audio_player(src, settings)));
    *deck.borrow_mut() = Some(player.clone());
    playing.set(false);
    position.set(0.0);
    spawn(async move {
        while let Some(event) = std::future::poll_fn(|w| player.borrow_mut().poll_next(w)).await {
            match event {
                AudioEvent::Load { duration } => length.set(duration.map_or(0.0, |d| d.as_secs_f64())),
                AudioEvent::Progress { position: at, duration } => {
                    position.set(at.as_secs_f64());
                    if let Some(d) = duration {
                        length.set(d.as_secs_f64());
                    }
                }
                AudioEvent::Playing => playing.set(true),
                AudioEvent::Paused => playing.set(false),
                AudioEvent::Ended => {
                    playing.set(false);
                    cx.emit(AudioPlayerEvent::Ended);
                }
                AudioEvent::Failed { error, message } => {
                    playing.set(false);
                    log::warn!(target: "ely::audio", "the player failed: {error:?} {message}");
                }
                _ => {}
            }
        }
    });
}

/// Keys and the waveform drive the platform's streaming player; its events move the fill and the times.
#[component]
pub fn AudioPlayer(props: AudioPlayerProps, cx: Scope<AudioPlayerEvent>) -> impl IntoElement {
    let deck: Deck = Rc::default();
    let (playing, position, length, looped) = (signal(false), signal(0.0_f64), signal(0.0_f64), signal(false));
    {
        let deck = deck.clone();
        effect(move || open(&deck, &props.src.get(), looped.get_untracked(), (playing, position, length), cx));
    }
    {
        let deck = deck.clone();
        cleanup(move || with(&deck, |p| p.close()));
    }
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let toggle = {
        let deck = deck.clone();
        move || {
            let next = !playing.get_untracked();
            with(&deck, |p| if next { p.play() } else { p.pause() });
            playing.set(next);
            cx.emit(AudioPlayerEvent::Play(next));
        }
    };
    let seek = {
        let deck = deck.clone();
        move |to: f64| {
            with(&deck, |p| p.seek(Duration::from_secs_f64(to.max(0.0))));
            position.set(to);
        }
    };
    let flip_loop = {
        let deck = deck.clone();
        move || {
            let next = !looped.get_untracked();
            looped.set(next);
            with(&deck, |p| {
                let mut settings = p.settings();
                settings.looped = next;
                p.set_settings(settings);
            });
        }
    };
    let played = move || if length.get() > 0.0 { (position.get() / length.get()).clamp(0.0, 1.0) } else { 0.0 };
    let waveform = move |tall: Points, seek: Rc<dyn Fn(f64)>| {
        let count = props.peaks.with(Vec::len).max(1);
        let bars = view().absolute().inset(space::S0).flex_row().items_center().gap(stroke::BORDER).pointer_events(PointerEvents::None).children((0..count).map(move |i| {
            let grow = animated_value(0.0);
            if reduce_motion() {
                grow.set(1.0);
            } else {
                grow.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::SLOW).delay(motion::EMPHASIS * i as f32 / count as f32).easing(motion::OUT));
            }
            let peak = props.peaks.with(|p| p.get(i).copied().unwrap_or(0.0)).clamp(0.04, 1.0) as f32;
            let past = move || (i as f64 + 0.5) / count as f64 <= played();
            view()
                .flex_grow(1.0)
                .basis(space::S0)
                .h(tall * peak)
                .bg(move || if past() { color::primary() } else { color::foreground() })
                .opacity(move || if past() { 1.0_f32 } else { 0.4_f32 })
                .bind_transform(TransformKind::ScaleY, &grow)
        }).collect::<Vec<_>>());
        let scrub = nsh_base::slider()
            .value(move || Some(SliderValue::Single(position.get().min(length.get()))))
            .min(0.0)
            .max(move || length.get().max(f64::EPSILON))
            .step(1.0)
            .accessibility_label(move || Some(name(4)))
            .on_change(move |next: &SliderValue| seek(next.end()))
            .w_full()
            .track_style(move |s| s.w_full().h(touch_height(tall)).justify_center())
            .indicator_style(|s| s.w_full().h(stroke::BORDER).bg(AdaptiveColor::TRANSPARENT))
            .range_style(|s| s.bg(AdaptiveColor::TRANSPARENT))
            .thumb_style(move |s| s.w(stroke::BORDER).h(tall))
            .thumb_class(Some(SharedString::from(format!("bg-primary focus-visible:outline-[{}px] focus-visible:outline-ring", stroke::BORDER.0))));
        view().relative().w_full().child(bars).child(scrub)
    };
    let time = move |remaining: bool| {
        let at = move || if remaining { length.get() - position.get() } else { position.get() };
        typeset(text(move || SharedString::from(if remaining { format!("-{}", clock(at())) } else { clock(at()) })), text::LABEL)
            .accessible(true)
            .label(move || SharedString::from(format!("{} {}", name(if remaining { 6 } else { 5 }), clock(at()))))
            .text_color(move || if remaining { color::muted_foreground() } else { color::foreground() })
    };
    let play_key = move |side: Points, toggle: Rc<dyn Fn()>| {
        let pop = animated_value(1.0);
        nsh_base::button()
            .accessibility_label(move || Some(name(if playing.get() { 1 } else { 0 })))
            .on_press(move || {
                if !reduce_motion() {
                    pop.keyframes([Keyframe::new(0.6), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
                }
                toggle();
            })
            .size(touch_height(side))
            .items_center()
            .justify_center()
            .rounded(radius::FULL)
            .bg(move || if playing.get() { color::primary() } else { color::foreground() })
            .text_color(move || if playing.get() { color::primary_foreground() } else { color::background() })
            .focus_visible(|s| s.border(stroke::BORDER).border_color(color::ring))
            .child(view().bind_transform(TransformKind::Scale, &pop).child(icon().glyph(move || if playing.get() { IconGlyph::Pause } else { IconGlyph::Play }).size(Size::Large)))
    };
    let (toggle, seek, flip_loop): (Rc<dyn Fn()>, Rc<dyn Fn(f64)>, Rc<dyn Fn()>) = (Rc::new(toggle), Rc::new(seek), Rc::new(flip_loop));
    let body = dynamic(move || {
        let title = typeset(text(props.title), text::TITLE).number_of_lines(1).text_color(color::foreground);
        if props.variant.get() == AudioPlayerVariant::Strip {
            return view()
                .flex_row()
                .items_center()
                .gap(space::S3)
                .child(play_key(space::S10, toggle.clone()))
                .child(view().flex_1().gap(space::S0).child(title).child(waveform(space::S8, seek.clone())))
                .child(time(false))
                .into_element();
        }
        let flip_loop = flip_loop.clone();
        let transport = view()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(space::S3)
            .child(icon_button().glyph(IconGlyph::Previous).label(Prop::bind(move || name(2))).variant(IconButtonVariant::Quiet).size(Size::Large).on_press(move || cx.emit(AudioPlayerEvent::Previous)))
            .child(play_key(space::S12, toggle.clone()))
            .child(icon_button().glyph(IconGlyph::Next).label(Prop::bind(move || name(3))).variant(IconButtonVariant::Quiet).size(Size::Large).on_press(move || cx.emit(AudioPlayerEvent::Next)))
            .child(
                state_transition(nsh_base::toggle())
                    .pressed(looped)
                    .accessibility_label(move || Some(name(if looped.get() { 7 } else { 8 })))
                    .on_change(move |_: &bool| flip_loop())
                    .hit_slop(touch_slop(nsh_core::Size::new(size::CONTROL_LARGE, size::CONTROL_LARGE)))
                    .size(size::CONTROL_LARGE)
                    .items_center()
                    .justify_center()
                    .rounded(radius::MD)
                    .text_color(move || if looped.get() { color::primary() } else { color::muted_foreground() })
                    .focus_visible(|s| s.border(stroke::BORDER).border_color(color::ring))
                    .child(icon().glyph(IconGlyph::Loop)),
            );
        view()
            .gap(space::S3)
            .child(view().gap(space::S0).child(title).child(typeset(text(props.source), text::CAPTION).number_of_lines(1).text_color(color::muted_foreground)))
            .child(waveform(space::S16, seek.clone()))
            .child(view().flex_row().justify_between().child(time(false)).child(time(true)))
            .child(transport)
            .into_element()
    });
    view()
        .p(move || if props.variant.get() == AudioPlayerVariant::Strip { space::S2 } else { space::S4 })
        .rounded(radius::MD)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .child(body)
}
