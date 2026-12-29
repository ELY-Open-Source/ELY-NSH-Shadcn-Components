//! 0232 VideoPlayer: a video with its title, captions and controls over it, which leave while it plays untouched.

use std::time::Duration;

use nsh_core::{ResizeMode, TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        icon::IconGlyph,
        lightbox::round_button,
        look::{either, named, says},
        media_controls::{MediaControlsVariant, NARROW, media_controls},
        spinner::spinner,
        text::typeset,
    },
    tokens::{TypeStyle, color, motion, radius, space, stroke, text},
};

/// The look of a [`VideoPlayer`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum VideoPlayerVariant {
    /// A 16:9 picture with round corners.
    #[default]
    Default,
    /// A 21:9 picture with square corners, to run across a page.
    Theater,
}

/// The props of [`VideoPlayer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VideoPlayerProps {
    /// The URL of the file or stream.
    pub src: Prop<SharedString>,
    /// The title, over the picture's top left corner; screen readers name the controls and the full screen by it.
    pub title: Prop<SharedString>,
    /// The picture shown until the first frame.
    #[prop(default)]
    pub poster: Prop<SharedString>,
    /// What screen readers say: play, pause, skip back, skip ahead, settings, the timeline, mute, unmute, enter full screen, exit full screen, captions while they show, captions while they do not; last the words shown while it waits for data.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The captions, in order; empty shows no captions button.
    #[prop(default)]
    pub cues: Prop<Vec<SharedString>>,
    /// Where each caption starts, in seconds; it stands until the next one.
    #[prop(default)]
    pub times: Prop<Vec<f64>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<VideoPlayerVariant>,
}

/// What a [`VideoPlayer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VideoPlayerEvent {
    /// The play button started (true) or paused it.
    #[args(playing)]
    Play(bool),
    /// It went to the full screen (true) or came back.
    #[args(full)]
    Fullscreen(bool),
    /// The settings button was pressed.
    Settings,
}

/// How long the controls stay without a pointer, a finger or a key, in milliseconds.
const IDLE: f32 = motion::HOLD * 2.0;

/// The controls come back for a pointer, a finger, a key or the focus, and stay while it is paused or a screen reader runs.
#[component]
pub fn VideoPlayer(props: VideoPlayerProps, cx: Scope<VideoPlayerEvent>) -> impl IntoElement {
    let (paused, muted, captions, full, waiting) = (signal(true), signal(false), signal(true), signal(false), signal(false));
    let (at, length, pokes) = (signal(0.0_f64), signal(0.0_f64), stored(0_u32));
    let (small, large, root) = (element_ref(), element_ref(), element_ref());
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    // Without the word for one state a switch keeps the one for the other: what was turned on can be turned off.
    let turned = move |on: bool, words: [usize; 2]| either(name(words[usize::from(on)]), || name(words[usize::from(!on)]));
    let sounding = move || turned(muted.get(), [6, 7]);
    let captioned = move || turned(captions.get(), [11, 10]);
    let theater = move || props.variant.get() == VideoPlayerVariant::Theater;
    let (shown, awake) = (animated_value(1.0), signal(true));
    // What has faded takes no press: that press only brings it back.
    let reach = move || if awake.get() { PointerEvents::Auto } else { PointerEvents::None };
    let wake = move || {
        awake.set(true);
        animate(&shown, 1.0, motion::FAST, motion::OUT);
        let this = pokes.get().wrapping_add(1);
        pokes.replace(this);
        set_timeout(Duration::from_millis(IDLE as u64), move || {
            if pokes.get() == this && !paused.get_untracked() && !untracked(screen_reader) {
                awake.set(false);
                animate(&shown, 0.0, motion::SLOW, motion::OUT);
            }
        });
    };
    // A platform may keep faded buttons from a screen reader, so they stay while one runs.
    effect(move || {
        if paused.get() || screen_reader() {
            awake.set(true);
            animate(&shown, 1.0, motion::FAST, motion::OUT);
        }
    });
    root.on_focus_in(wake);
    let seek = move |to: f64| {
        if full.get_untracked() { large.seek(to) } else { small.seek(to) }
        at.set(to);
    };
    let expand = move |next: bool| {
        full.set(next);
        if !next {
            // The picture in the page goes on where the large one was.
            small.seek(at.get_untracked());
        }
        cx.emit(VideoPlayerEvent::Fullscreen(next));
    };
    let cue = computed(move || {
        let current = props.times.with(|t| t.iter().rposition(|start| *start <= at.get()));
        current.and_then(|i| props.cues.with(|c| c.get(i).cloned())).filter(|c| captions.get() && says(c))
    });
    // Controls in two rows would cover a small picture and the buttons in its corner, so they stand under it; only a full screen has the height.
    let room = signal(if is_desktop() { f32::MAX } else { 0.0 });
    let under = move |fullscreen: bool| !fullscreen && room.get() < NARROW + space::S3.0 * 2.0;
    let plate = |words: Text, style: TypeStyle| typeset(words, style).px(space::S2).py(space::S1).rounded(radius::MD).bg(color::overlay).text_color(color::stage_foreground);
    let heavy = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };
    let stage = move |fullscreen: bool| {
        let foot = animated_value(0.0);
        effect(move || {
            if under(fullscreen) {
                foot.set(0.0);
            }
        });
        let sound = move || round_button(move || if muted.get() { IconGlyph::VolumeOff } else { IconGlyph::Volume }, Prop::bind(sounding), color::stage_foreground, Prop::from(false))
            .bg(color::overlay)
            .on_press(move || muted.update(|m| *m = !*m));
        let words = move || {
            // A line under the glyph while they show, for those who do not see a shade.
            let line = view().absolute().bottom(space::S1_5).w(space::S3).h(stroke::LINE).rounded(radius::FULL).bg(color::stage_foreground).style_when(move || !captions.get(), |s| s.hidden());
            round_button(|| IconGlyph::Captions, Prop::bind(captioned), color::stage_foreground, Prop::from(false)).bg(color::overlay).on_press(move || captions.update(|c| *c = !*c)).child(line)
        };
        let screen = move || round_button(move || if fullscreen { IconGlyph::Collapse } else { IconGlyph::Expand }, Prop::bind(move || turned(fullscreen, [8, 9])), color::stage_foreground, Prop::from(false))
            .bg(color::overlay)
            .on_press(move || expand(!fullscreen));
        let corner = view()
            .absolute()
            .top(space::S3)
            .right(space::S3)
            .flex_row()
            .gap(space::S2)
            .bind_opacity(&shown)
            .pointer_events(reach)
            .child(named(sounding, sound))
            .child(named(move || if props.cues.with(|c| c.iter().any(|c| says(c))) { captioned() } else { SharedString::default() }, words))
            .child(named(move || turned(fullscreen, [8, 9]), screen));
        let title = dynamic(move || {
            props.title.with(|t| says(t)).then(|| {
                view().absolute().top(space::S3).left(space::S3).right(relative(0.5)).items_start().bind_opacity(&shown).pointer_events(PointerEvents::None).child(plate(text(props.title).number_of_lines(1), heavy))
            })
        });
        let wait = when(waiting, move || {
            let words = move || name(12);
            view().absolute().inset(space::S0).items_center().justify_center().pointer_events(PointerEvents::None).child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .px(space::S3)
                    .py(space::S2)
                    .rounded(radius::FULL)
                    .bg(color::overlay)
                    .text_color(color::stage_foreground)
                    // The words beside it say it already.
                    .child(view().accessibility_elements_hidden(true).child(spinner().label(Prop::bind(words)).size(Size::Small)))
                    .child(when(move || says(&words()), move || typeset(text(words), heavy))),
            )
        });
        // It stands at the foot of the picture, over the controls while those show.
        let caption = view()
            .absolute()
            .left(space::S4)
            .right(space::S4)
            .bottom(space::S4)
            .items_center()
            .pointer_events(PointerEvents::None)
            .bind_transform(TransformKind::TranslateY, &foot.mul(&shown).mul(-1.0))
            .child(dynamic(move || cue.get().map(|line| plate(text(line), text::BODY).text_center())));
        let controls = move |variant: MediaControlsVariant| media_controls()
            .label(props.title)
            .playing(Prop::bind(move || !paused.get()))
            .at(at)
            .duration(length)
            .labels(Prop::bind(move || (0..6).map(name).collect::<Vec<_>>()))
            .variant(variant)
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
        let this = if fullscreen { large } else { small };
        let picture = video(move || props.src.get().to_string())
            .element_ref(&this)
            .poster(move || props.poster.get().to_string())
            .absolute()
            .inset(space::S0)
            .object_fit(move || if theater() && !fullscreen { ResizeMode::Cover } else { ResizeMode::Contain })
            .paused(move || paused.get() || full.get() != fullscreen)
            .muted(muted)
            .on_load(move |info: &VideoInfo| {
                length.set(f64::from(info.duration));
                this.seek(at.get_untracked());
            })
            .on_progress(move |p: &VideoProgress| {
                if full.get_untracked() == fullscreen {
                    at.set(f64::from(p.current_time));
                    length.set(f64::from(p.duration));
                }
            })
            .on_buffer(move |now: &bool| waiting.set(*now))
            .on_end(move || paused.set(true))
            .on_error(move |message: &str| log::warn!(target: "ely::video", "the video failed: {message}"));
        let over = move || {
            view()
                .absolute()
                .left(space::S3)
                .right(space::S3)
                .bottom(space::S3)
                .bind_opacity(&shown)
                .pointer_events(reach)
                .on_layout(move |frame: &Bounds<Points>| foot.set((frame.size.height + space::S1).0))
                .child(controls(MediaControlsVariant::Float))
        };
        let scene = view()
            .relative()
            .w_full()
            .overflow_hidden()
            .rounded(move || if theater() || fullscreen { radius::NONE } else { radius::XL })
            .bg(color::stage)
            .style_with(move |s| match (fullscreen, theater()) {
                (true, _) => s.flex_1(),
                (_, true) => s.aspect_ratio(21.0 / 9.0),
                _ => s.aspect_ratio(16.0 / 9.0),
            })
            .on_mouse_move(move |_: &MouseEvent| wake())
            // A press or a key inside wakes the controls; neither a Tab stop nor an element screen readers meet, so they are read on their own.
            .focusable(false)
            .accessible(false)
            .on_press(wake)
            .on_key_down(move |_: &KeyEvent| wake())
            .child(picture)
            .child(title)
            .child(wait)
            .child(caption)
            .child(corner)
            .child(when(move || !under(fullscreen), over));
        view()
            .w_full()
            .style_when(move || fullscreen, |s| s.flex_1())
            .child(scene)
            .child(when(move || under(fullscreen), move || view().pt(space::S2).child(controls(MediaControlsVariant::Default))))
    };
    let screen = move || {
        nsh_base::dialog()
            .label(props.title)
            .presentation(ModalPresentation::FullScreen)
            .animation(move || if reduce_motion() { ModalAnimation::None } else { ModalAnimation::Fade })
            .on_cancel(move || expand(false))
            .child(view().flex_1().bg(color::stage).p_safe_area().child(stage(true)))
    };
    view()
        .element_ref(&root)
        .w_full()
        .on_layout(move |frame: &Bounds<Points>| room.set(frame.size.width.0))
        .child(stage(false))
        .child(when(full, screen))
}
