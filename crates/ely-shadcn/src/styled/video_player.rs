//! 0232 VideoPlayer: a picture under a floating transport plate; the plate and the corner keys fade out while it plays untouched, captions rise on an ink plate, a buffering tag scans, the full-screen key lifts it over the app (reference image 7 chart panel tags, image 4 transport keys).

use std::time::Duration;

use nsh_core::{PointerEvents, TransformKind, prelude::*};

use crate::{
    motion::animate,
    styled::{
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        media_controls::{MediaControlsVariant, media_controls},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`VideoPlayer`]; `inline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum VideoPlayerVariant {
    /// A framed 16:9 picture in the page.
    #[default]
    Inline,
    /// A bare 21:9 picture on ink, the plate across its foot.
    Theater,
}

/// The props of [`VideoPlayer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VideoPlayerProps {
    /// The file or stream URL.
    pub src: Prop<SharedString>,
    /// The tag in the top left.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The picture shown until the first frame.
    #[prop(default)]
    pub poster: Prop<SharedString>,
    /// What screen readers say and the buffering tag: play, pause, skip back, skip ahead, settings, the rail, mute, unmute, full screen, leave full screen, captions on, captions off, buffering.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The caption cues.
    #[prop(default)]
    pub cues: Prop<Vec<SharedString>>,
    /// Each cue's start, in seconds.
    #[prop(default)]
    pub times: Prop<Vec<f64>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<VideoPlayerVariant>,
}

/// What a [`VideoPlayer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VideoPlayerEvent {
    /// It started (true) or paused.
    #[args(playing)]
    Play(bool),
    /// It entered (true) or left full screen.
    #[args(full)]
    Fullscreen(bool),
    /// The settings key.
    Settings,
}

/// Milliseconds without a pointer move before the plate fades while playing.
const IDLE: u64 = 2400;

/// The platform's player under the app's own keys; seeks go through the element's ref, full screen moves the picture into an overlay and back to where it was.
#[component]
pub fn VideoPlayer(props: VideoPlayerProps, cx: Scope<VideoPlayerEvent>) -> impl IntoElement {
    let (paused, muted, captions, full, buffering) = (signal(true), signal(false), signal(true), signal(false), signal(false));
    let (at, length, pokes) = (signal(0.0_f64), signal(0.0_f64), signal(0_u32));
    let (refs, root) = ((element_ref(), element_ref()), element_ref());
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let shown = animated_value(1.0);
    let wake = move || {
        animate(&shown, 1.0, motion::FAST, motion::OUT);
        pokes.update(|n| *n += 1);
        let this = pokes.get_untracked();
        set_timeout(Duration::from_millis(IDLE), move || {
            if pokes.get_untracked() == this && !paused.get_untracked() && !untracked(screen_reader) {
                animate(&shown, 0.0, motion::SLOW, motion::OUT);
            }
        });
    };
    // A platform may keep faded keys from a screen reader, so they stay while one runs.
    effect(move || {
        if paused.get() || screen_reader() {
            animate(&shown, 1.0, motion::FAST, motion::OUT);
        }
    });
    root.on_focus_in(wake);
    let seek = move |to: f64| {
        let target = if full.get_untracked() { refs.1 } else { refs.0 };
        target.seek(to);
        at.set(to);
    };
    let cue = computed(move || props.times.with(|t| t.iter().rposition(|s| *s <= at.get())).and_then(|i| props.cues.with(|c| c.get(i).cloned())));
    let scan = animated_value(0.0);
    effect(move || {
        if buffering.get() && !reduce_motion() {
            scan.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).infinite());
        } else {
            scan.set(0.0);
        }
    });
    let stage = move |fullscreen: bool| {
        let theater = move || props.variant.get() == VideoPlayerVariant::Theater;
        let corner = view()
            .absolute()
            .top(space::S2)
            .right(space::S2)
            .flex_row()
            .gap(space::S1)
            .bind_opacity(&shown)
            .child(icon_button().glyph(move || if muted.get() { IconGlyph::VolumeOff } else { IconGlyph::Volume }).label(Prop::bind(move || name(if muted.get() { 7 } else { 6 }))).variant(IconButtonVariant::Primary).on_press(move || muted.update(|m| *m = !*m)))
            .child(icon_button().glyph(IconGlyph::Captions).label(Prop::bind(move || name(if captions.get() { 10 } else { 11 }))).variant(move || if captions.get() { IconButtonVariant::Accent } else { IconButtonVariant::Primary }).on_press(move || captions.update(|c| *c = !*c)))
            .child(icon_button().glyph(if fullscreen { IconGlyph::Collapse } else { IconGlyph::Expand }).label(Prop::bind(move || name(if fullscreen { 9 } else { 8 }))).variant(IconButtonVariant::Primary).on_press(move || {
                let next = !full.get_untracked();
                full.set(next);
                cx.emit(VideoPlayerEvent::Fullscreen(next));
            }));
        let controls = media_controls()
            .label(props.title)
            .playing(move || !paused.get())
            .at(at)
            .duration(length)
            .labels(Prop::bind(move || (0..6).map(name).collect::<Vec<_>>()))
            .variant(MediaControlsVariant::Float)
            .on_play(move |playing: &bool| {
                paused.set(!*playing);
                wake();
                cx.emit(VideoPlayerEvent::Play(*playing));
            })
            .on_seek(move |to: &f64| {
                seek(*to);
                wake();
            })
            .on_settings(move || cx.emit(VideoPlayerEvent::Settings));
        view()
            .relative()
            .w_full()
            .style_when(move || fullscreen, |s| s.size_full())
            .style_when(move || !fullscreen, |s| s.aspect_ratio(if theater() { 21.0 / 9.0 } else { 16.0 / 9.0 }))
            .overflow_hidden()
            .bg(color::inverse)
            .on_mouse_move(move |_: &MouseEvent| wake())
            // A press or a key inside wakes the controls; neither a Tab stop nor an element screen readers meet, so they are read on their own.
            .focusable(false)
            .accessible(false)
            .on_press(move || wake())
            .on_key_down(move |_: &KeyEvent| wake())
            .child(
                video(move || props.src.get().to_string())
                    .element_ref(if fullscreen { &refs.1 } else { &refs.0 })
                    .poster(move || props.poster.get().to_string())
                    .absolute()
                    .inset(space::S0)
                    .paused(move || paused.get() || full.get() != fullscreen)
                    .muted(muted)
                    .on_load(move |info: &VideoInfo| {
                        length.set(info.duration as f64);
                        let target = if fullscreen { refs.1 } else { refs.0 };
                        target.seek(at.get_untracked());
                    })
                    .on_progress(move |p: &VideoProgress| {
                        if full.get_untracked() == fullscreen {
                            at.set(p.current_time as f64);
                            length.set(p.duration as f64);
                        }
                    })
                    .on_buffer(move |waiting: &bool| buffering.set(*waiting))
                    .on_end(move || paused.set(true))
                    .on_error(move |message: &str| log::warn!(target: "ely::video", "the video failed: {message}")),
            )
            .child(view().absolute().top(space::S2).left(space::S2).bind_opacity(&shown).pointer_events(PointerEvents::None).child(typeset(text(props.title), text::MICRO).px(space::S1).bg(color::inverse).text_color(color::inverse_foreground)))
            .child(corner)
            .child(
                view()
                    .absolute()
                    .top(space::S0)
                    .bottom(space::S0)
                    .left(space::S0)
                    .right(space::S0)
                    .items_center()
                    .justify_center()
                    .pointer_events(PointerEvents::None)
                    .style_when(move || !buffering.get(), |s| s.hidden())
                    .child(
                        view()
                            .relative()
                            .overflow_hidden()
                            .px(space::S2)
                            .py(space::S1)
                            .bg(color::inverse)
                            .border(stroke::HAIRLINE)
                            .border_color(color::inverse_line)
                            .child(view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(space::S4).bg(color::inverse_accent).opacity(0.5).bind_transform(TransformKind::TranslateX, &scan.interpolate(&[0.0, 1.0], &[-space::S4.0, space::S9.0 * 2.0])))
                            .child(typeset(text(move || name(12)), text::LABEL).text_color(color::inverse_foreground)),
                    ),
            )
            .child(
                view()
                    .absolute()
                    .left(space::S4)
                    .right(space::S4)
                    .bottom(space::S9 + space::S6)
                    .items_center()
                    .pointer_events(PointerEvents::None)
                    .child(dynamic(move || match cue.get().filter(|_| captions.get()) {
                        Some(line) => typeset(text(line), text::INPUT).text_center().px(space::S2).py(space::S1).rounded(radius::KEY).bg(color::inverse).text_color(color::inverse_foreground).into_element(),
                        None => view().into_element(),
                    })),
            )
            .child(view().absolute().left(space::S2).right(space::S2).bottom(space::S2).bind_opacity(&shown).child(controls))
    };
    view()
        .element_ref(&root)
        .w_full()
        .rounded(radius::MICRO)
        .overflow_hidden()
        .border(move || if props.variant.get() == VideoPlayerVariant::Theater { space::S0 } else { stroke::BORDER })
        .border_color(color::foreground)
        .child(stage(false))
        .child(when(move || full.get(), move || overlay().absolute().inset(space::S0).bg(color::inverse).child(stage(true))))
}
