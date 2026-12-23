//! 0096 VideoFrame: a muted, looping video under its title, a live or paused badge, the time code and a pause button.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        look::says,
        badge::{BadgeVariant, badge},
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        qr_code::{dark, light},
        text::typeset,
    },
    tokens::{color, motion, opacity, radius, space, stroke, text},
};

/// The look of a [`VideoFrame`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum VideoFrameVariant {
    /// Rounded corners.
    #[default]
    Default,
    /// Square corners, for a container that rounds its own.
    Bleed,
}

/// The props of [`VideoFrame`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VideoFrameProps {
    /// The file or stream URL; it plays muted and loops.
    pub src: Prop<SharedString>,
    /// The title in the top left.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The time code's text: `{t}` is minutes:seconds:frames; empty shows none.
    #[prop(default)]
    pub timecode: Prop<SharedString>,
    /// The badge in the top right while it plays; empty shows none.
    #[prop(default)]
    pub live: Prop<SharedString>,
    /// The badge while it is paused; empty shows none.
    #[prop(default)]
    pub paused: Prop<SharedString>,
    /// What screen readers call the button while it is paused; without this or `pause` there is no button, and the video plays.
    #[prop(default)]
    pub play: Prop<SharedString>,
    /// What screen readers call the button while it plays.
    #[prop(default)]
    pub pause: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<VideoFrameVariant>,
}

/// What a [`VideoFrame`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VideoFrameEvent {
    /// The button paused (true) or resumed (false) it; losing the button resumes it too.
    Pause(bool),
}

/// Frames per second the time code counts.
const FPS: f32 = 25.0;

/// `seconds` as minutes:seconds:frames.
fn timecode(seconds: f32) -> String {
    let frames = (seconds * FPS) as u32;
    let fps = FPS as u32;
    format!("{:02}:{:02}:{:02}", frames / (60 * fps), frames / fps % 60, frames % fps)
}

/// A row of controls at the top or the foot of the picture, over a shade that fades towards the middle.
fn strip(top: bool) -> View {
    let row = view()
        .absolute()
        .left(space::S0)
        .right(space::S0)
        .flex_row()
        .items_center()
        .justify_between()
        .gap(space::S3)
        .p(space::S3)
        .gradient_from(|| dark().opacity(opacity::HOVER))
        .gradient_to(AdaptiveColor::TRANSPARENT);
    if top { row.top(space::S0).pb(space::S10).bg_linear_to_b() } else { row.bottom(space::S0).pt(space::S10).bg_linear_to_t() }
}

/// A video at 16:9; a line at its foot follows the playback.
#[component]
pub fn VideoFrame(props: VideoFrameProps, cx: Scope<VideoFrameEvent>) -> impl IntoElement {
    let (paused, at) = (signal(false), signal(0.0_f32));
    let (played, last) = (animated_value(0.0), stored(0.0_f32));
    let status = move || Some(if paused.get() { props.paused.get() } else { props.live.get() }).filter(|s| says(s)).unwrap_or_default();
    let state = move || {
        badge()
            .label(Prop::bind(status))
            .variant(Prop::bind(move || if paused.get() { BadgeVariant::Secondary } else { BadgeVariant::Live }))
            .rounded(radius::FULL)
            .bg(color::background)
    };
    let switches = move || props.play.with(|p| says(p)) && props.pause.with(|p| says(p));
    effect(move || {
        if !switches() && paused.get_untracked() {
            paused.set(false);
            cx.emit(VideoFrameEvent::Pause(false));
        }
    });
    let titled = move || props.title.with(|t| says(t));
    let timed = move || props.timecode.with(|t| says(t));
    let pause = move || {
        icon_button()
            .glyph(Prop::bind(move || if paused.get() { IconGlyph::Play } else { IconGlyph::Pause }))
            .label(Prop::bind(move || if paused.get() { props.play.get() } else { props.pause.get() }))
            .variant(IconButtonVariant::Secondary)
            .size(Size::Small)
            .on_press(move || {
                let next = !paused.get_untracked();
                paused.set(next);
                cx.emit(VideoFrameEvent::Pause(next));
            })
    };
    let clock = move || SharedString::from(props.timecode.with(|t| t.replace("{t}", &timecode(at.get()))));
    let picture = video(move || props.src.get().to_string())
        .absolute()
        .inset(space::S0)
        .paused(paused)
        .muted(true)
        .repeat(true)
        .on_progress(move |p: &VideoProgress| {
            at.set(p.current_time);
            let share = if p.duration > 0.0 { (p.current_time / p.duration).clamp(0.0, 1.0) } else { 0.0 };
            // Starting over, the line goes back at once.
            if share < last.replace(share) {
                played.set(share);
            } else {
                animate(&played, share, motion::SLOW, motion::LINEAR);
            }
        });
    view()
        .role(AccessibilityRole::Group)
        .label(props.title)
        .relative()
        .w_full()
        .aspect_ratio(16.0 / 9.0)
        .overflow_hidden()
        .rounded(move || if props.variant.get() == VideoFrameVariant::Bleed { radius::NONE } else { radius::LG })
        .bg(color::muted)
        .child(picture)
        .child(when(move || titled() || !status().is_empty(), move || {
            strip(true)
                .child(typeset(text(props.title).number_of_lines(1), text::LABEL).flex_1().text_color(light))
                .child(view().max_w(relative(0.5)).child(when(move || !status().is_empty(), state)))
        }))
        .child(when(move || switches() || timed(), move || {
            strip(false)
                .child(when(switches, pause))
                .child(typeset(text(clock).number_of_lines(1), text::CAPTION).flex_shrink(1.0).tabular_nums().text_color(light))
        }))
        .child(view().absolute().left(space::S0).right(space::S0).bottom(space::S0).h(stroke::LINE).bg(light).origin_left().bind_transform(TransformKind::ScaleX, &played))
}
