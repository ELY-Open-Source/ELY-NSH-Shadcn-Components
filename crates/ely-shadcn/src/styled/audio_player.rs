//! 0231 AudioPlayer: plays a file or a stream, with its waveform to seek along.

use std::{cell::RefCell, rc::Rc, time::Duration};

use nsh_base::SliderValue;
use nsh_core::{
    audio::{AudioEvent, PlayerSettings},
    prelude::*,
};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    styled::{
        button::{ButtonVariant, face, height},
        icon::{IconGlyph, icon},
        icon_button::{IconButtonVariant, icon_button},
        look::{self, either, named, says},
        media_controls::play_button,
        scrubber::{clock, elapsed_and_left, scrubber, thumb_states},
        text::typeset,
    },
    tokens::{TypeStyle, color, opacity, radius, space, stroke, text},
};

/// The look of an [`AudioPlayer`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AudioPlayerVariant {
    /// A card: the title, the waveform and the buttons.
    #[default]
    Default,
    /// One row: play, the title over the waveform and the time.
    Strip,
}

/// The props of [`AudioPlayer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AudioPlayerProps {
    /// The file or stream: a bundled asset, a relative path, a `file:` or an `http(s)` URL.
    pub src: Prop<SharedString>,
    /// The title; it names the way along the sound when `labels` do not.
    pub title: Prop<SharedString>,
    /// The line under the title; empty shows none.
    #[prop(default)]
    pub source: Prop<SharedString>,
    /// The waveform: how loud each part of the sound is, 0 to 1. Empty shows a timeline in its place.
    #[prop(default)]
    pub peaks: Prop<Vec<f64>>,
    /// What screen readers say: play, pause, previous, next, the waveform, elapsed, remaining, repeat while it repeats, repeat while it does not.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AudioPlayerVariant>,
}

/// What an [`AudioPlayer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AudioPlayerEvent {
    /// The play button started (true) or paused it.
    #[args(playing)]
    Play(bool),
    /// The previous button was pressed.
    Previous,
    /// The next button was pressed.
    Next,
    /// It played to its end.
    Ended,
}

/// The player of the current source, closed when the source changes and when the component goes.
type Player = Rc<RefCell<Option<Rc<RefCell<nsh_core::prelude::AudioPlayer>>>>>;

/// The platform's player and what it last said.
#[derive(Clone, Copy)]
struct Deck {
    player: Stored<Player>,
    playing: Signal<bool>,
    position: Signal<f64>,
    length: Signal<f64>,
    repeats: Signal<bool>,
}

impl Deck {
    fn new() -> Self {
        let player = Player::default();
        let kept = player.clone();
        cleanup(move || {
            if let Some(player) = kept.borrow_mut().take() {
                player.borrow().close();
            }
        });
        Self { player: stored(player), playing: signal(false), position: signal(0.0), length: signal(0.0), repeats: signal(false) }
    }

    fn with(self, act: impl FnOnce(&nsh_core::prelude::AudioPlayer)) {
        if let Some(player) = self.player.get().borrow().as_ref() {
            act(&player.borrow());
        }
    }

    /// Opens `src` in place of the source before it and follows what the platform says of it.
    fn open(self, src: &str, cx: Scope<AudioPlayerEvent>) {
        self.with(|p| p.close());
        let mut settings = PlayerSettings::default();
        settings.looped = self.repeats.get_untracked();
        let player = Rc::new(RefCell::new(nsh_core::prelude::audio_player(src, settings)));
        // Its length is known, and it can be sought along, before it first plays.
        player.borrow().preload();
        *self.player.get().borrow_mut() = Some(player.clone());
        self.playing.set(false);
        self.position.set(0.0);
        self.length.set(0.0);
        spawn(async move {
            while let Some(event) = std::future::poll_fn(|w| player.borrow_mut().poll_next(w)).await {
                match event {
                    AudioEvent::Load { duration } => self.length.set(duration.map_or(0.0, |d| d.as_secs_f64())),
                    AudioEvent::Progress { position, duration } => {
                        self.position.set(position.as_secs_f64());
                        if let Some(d) = duration {
                            self.length.set(d.as_secs_f64());
                        }
                    }
                    AudioEvent::Playing => self.playing.set(true),
                    AudioEvent::Paused => self.playing.set(false),
                    AudioEvent::Ended => {
                        self.playing.set(false);
                        cx.emit(AudioPlayerEvent::Ended);
                    }
                    AudioEvent::Failed { error, message } => {
                        self.playing.set(false);
                        log::warn!(target: "ely::audio", "the player failed: {error:?} {message}");
                    }
                    _ => {}
                }
            }
        });
    }

    fn play(self, next: bool) {
        self.with(|p| if next { p.play() } else { p.pause() });
        self.playing.set(next);
    }

    fn seek(self, to: f64) {
        self.with(|p| p.seek(Duration::from_secs_f64(to.max(0.0))));
        self.position.set(to);
    }

    fn repeat(self, next: bool) {
        self.repeats.set(next);
        self.with(|p| {
            let mut settings = p.settings();
            settings.looped = next;
            p.set_settings(settings);
        });
    }
}

/// The least width of a bar of the waveform with the gap after it.
const PITCH: f32 = space::S1.0 + stroke::BORDER.0;

/// The least height of a bar, as a share of the waveform's.
const QUIET: f64 = 0.06;

/// `peaks` as at most `most` bars, the loudest of those that share one.
fn bars(peaks: &[f64], most: usize) -> Vec<f64> {
    let count = peaks.len().min(most.max(1));
    (0..count).map(|i| peaks[i * peaks.len() / count..(i + 1) * peaks.len() / count].iter().copied().fold(0.0, f64::max)).collect()
}

/// Drags, presses and the arrow keys on the waveform seek; the played part is in the primary color.
#[component]
pub fn AudioPlayer(props: AudioPlayerProps, cx: Scope<AudioPlayerEvent>) -> impl IntoElement {
    let deck = Deck::new();
    effect(move || {
        let src = props.src.get();
        untracked(|| deck.open(&src, cx));
    });
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let labeled = move |i: usize| Prop::bind(move || name(i));
    // The way along it is always there, so it goes by the title when it has no name.
    let along = move || either(name(4), || props.title.get());
    // Without the word for one state a switch keeps the one for the other: what was turned on can be turned off.
    let playing = move || either(name(usize::from(deck.playing.get())), || name(usize::from(!deck.playing.get())));
    let repeating = move || if deck.repeats.get() { either(name(7), || name(8)) } else { either(name(8), || name(7)) };
    let play = move || {
        play_button(move || deck.playing.get(), playing, move || {
            let next = !deck.playing.get_untracked();
            deck.play(next);
            cx.emit(AudioPlayerEvent::Play(next));
        })
    };
    let drawn = computed(move || props.peaks.with(|p| !p.is_empty()));
    let time = move |left: bool| {
        let shown = move || {
            let (played, rest) = elapsed_and_left(deck.position.get(), deck.length.get());
            clock(if left { rest } else { played })
        };
        typeset(text(move || SharedString::from(if left { format!("-{}", shown()) } else { shown() })).number_of_lines(1), text::CAPTION)
            .accessible(true)
            .label(move || SharedString::from(format!("{} {}", name(if left { 6 } else { 5 }), shown()).trim().to_string()))
            .tabular_nums()
            .text_color(color::muted_foreground)
    };
    let waveform = move |tall: Points| {
        let room = signal(0.0_f32);
        let heights = computed(move || props.peaks.with(|p| bars(p, (room.get() / PITCH) as usize)));
        let row = dynamic(move || {
            let heights = heights.get();
            let count = heights.len() as f64;
            let bar = move |(i, peak): (usize, f64)| {
                let past = move || deck.position.get() >= (i as f64 + 0.5) / count * deck.length.get() && deck.length.get() > 0.0;
                view()
                    .flex_1()
                    .h(relative(peak.clamp(QUIET, 1.0) as f32))
                    .rounded(radius::FULL)
                    .bg(move || if past() { color::primary() } else { color::muted_foreground().opacity(opacity::RING) })
            };
            view().size_full().flex_row().items_center().gap(stroke::LINE).children(heights.into_iter().enumerate().map(bar))
        });
        let slider = nsh_base::slider()
            .value(move || Some(SliderValue::Single(deck.position.get().min(deck.length.get()))))
            .min(0.0)
            .max(move || deck.length.get().max(f64::EPSILON))
            .step(1.0)
            .disabled(move || deck.length.get() <= 0.0)
            .accessibility_label(move || Some(along()))
            .on_change(move |next: &SliderValue| deck.seek(next.end()))
            .w_full()
            .track_style(move |s| s.w_full().h(touch_height(tall)))
            .thumb_style(move |s| s.w(stroke::LINE).h(tall).rounded(radius::FULL).bg(color::primary))
            .thumb_class(Some(thumb_states()));
        view()
            .w_full()
            .h(touch_height(tall))
            .justify_center()
            .on_layout(move |frame: &Bounds<Points>| room.set(frame.size.width.0))
            .child(view().absolute().left(space::S0).right(space::S0).h(tall).pointer_events(PointerEvents::None).child(row))
            .child(slider)
    };
    let timeline = move || {
        scrubber()
            .label(Prop::bind(along))
            .value(Prop::bind(move || deck.position.get()))
            .duration(Prop::bind(move || deck.length.get()))
            .on_seek(move |to: &f64| deck.seek(*to))
    };
    let repeat = move || {
        let side = height(Size::Default);
        let toggle = nsh_base::toggle()
            .pressed(deck.repeats)
            .accessibility_label(move || Some(repeating()))
            .hit_slop(touch_slop(nsh_core::Size::new(side, side)))
            .on_change(move |next: &bool| deck.repeat(*next))
            .items_center()
            .justify_center()
            .size(side);
        // A dot under the glyph while it repeats, for those who do not see the shade.
        let dot = view().absolute().bottom(space::S1).size(space::S1).rounded(radius::FULL).bg(color::primary).style_when(move || !deck.repeats.get(), |s| s.hidden());
        face(toggle, || ButtonVariant::Ghost).style_when(move || deck.repeats.get(), |s| s.bg(color::accent)).child(icon().glyph(IconGlyph::Loop).size(Size::Small)).child(dot)
    };
    let title = move |style: TypeStyle| typeset(text(props.title).number_of_lines(1), style).text_color(color::card_foreground);
    let card = move || {
        let step = move |glyph: IconGlyph, label: usize, event: AudioPlayerEvent| {
            named(move || name(label), move || {
                let event = event.clone();
                icon_button().glyph(glyph).label(labeled(label)).variant(IconButtonVariant::Ghost).on_press(move || cx.emit(event.clone()))
            })
        };
        let head = view()
            .gap(space::S0_5)
            .child(title(text::TITLE))
            .child(dynamic(move || props.source.with(|s| says(s)).then(|| typeset(text(props.source).number_of_lines(1), text::BODY).text_color(color::muted_foreground))));
        let wave = dynamic(move || {
            if drawn.get() {
                view().gap(space::S2).child(waveform(space::S12)).child(view().flex_row().justify_between().child(time(false)).child(time(true)))
            } else {
                view().child(timeline())
            }
        });
        let buttons = view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .child(step(IconGlyph::Previous, 2, AudioPlayerEvent::Previous))
            .child(named(playing, play))
            .child(step(IconGlyph::Next, 3, AudioPlayerEvent::Next));
        let foot = view().flex_row().items_center().child(view().flex_1()).child(buttons).child(view().flex_1().items_end().child(named(repeating, repeat)));
        look::card(view()).w_full().gap(space::S4).p(space::S6).child(head).child(wave).child(foot)
    };
    let strip = move || {
        let wave = dynamic(move || if drawn.get() { waveform(space::S6) } else { view().child(timeline()) });
        look::card(view())
            .w_full()
            .flex_row()
            .items_center()
            .gap(space::S4)
            .px(space::S4)
            .py(space::S3)
            .child(named(playing, play))
            .child(view().flex_1().gap(space::S1).child(title(text::LABEL)).child(wave))
            .child(dynamic(move || drawn.get().then(|| time(false))))
    };
    dynamic(move || match props.variant.get() {
        AudioPlayerVariant::Default => card(),
        AudioPlayerVariant::Strip => strip(),
    })
}
