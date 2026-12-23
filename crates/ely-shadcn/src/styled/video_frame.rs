//! 0096 VideoFrame: a video in a monitor bezel with crop marks, its title, a live or paused tag, the timecode, a progress rule and a play key (reference image 7 chart panel tags, image 4 transport keys).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`VideoFrame`]; `monitor` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum VideoFrameVariant {
    /// Ink bezel around the picture.
    #[default]
    Monitor,
    /// The picture alone, the tags over it.
    Bare,
}

/// The props of [`VideoFrame`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VideoFrameProps {
    /// The file or stream URL; it plays muted and loops.
    pub src: Prop<SharedString>,
    /// The tag in the top left.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The timecode text: `{t}` is minutes:seconds:frames.
    #[prop(default)]
    pub timecode: Prop<SharedString>,
    /// The state tag while it plays.
    #[prop(default)]
    pub live: Prop<SharedString>,
    /// The state tag while it is paused.
    #[prop(default)]
    pub paused: Prop<SharedString>,
    /// What screen readers call the key while paused.
    #[prop(default)]
    pub play: Prop<SharedString>,
    /// What screen readers call the key while playing.
    #[prop(default)]
    pub pause: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<VideoFrameVariant>,
}

/// What a [`VideoFrame`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VideoFrameEvent {
    /// The key paused (true) or resumed it.
    Pause(bool),
}

/// Frames per second the timecode counts.
const FPS: f32 = 25.0;

/// `seconds` as minutes:seconds:frames.
fn timecode(seconds: f32) -> String {
    let frames = (seconds * FPS) as u32;
    format!("{:02}:{:02}:{:02}", frames / (60 * FPS as u32), frames / FPS as u32 % 60, frames % FPS as u32)
}

/// A monitor; the progress rule follows playback over `TICK`, the live dot blinks over `PULSE`.
#[component]
pub fn VideoFrame(props: VideoFrameProps, cx: Scope<VideoFrameEvent>) -> impl IntoElement {
    let bare = move || props.variant.get() == VideoFrameVariant::Bare;
    let (paused, at) = (signal(false), signal(0.0_f32));
    let (played, blink) = (animated_value(0.0), animated_value(1.0));
    effect(move || {
        if !paused.get() && !reduce_motion() {
            blink.keyframes([Keyframe::new(1.0), Keyframe::new(0.2), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).infinite());
        } else {
            blink.set(1.0);
        }
    });
    let tag = |e: Text| typeset(e, text::MICRO).px(space::S1).bg(color::inverse).text_color(color::inverse_foreground);
    let key = state_transition(nsh_base::button())
        .accessibility_label(move || Some(if paused.get() { props.play.get() } else { props.pause.get() }))
        .on_press(move || {
            let next = !paused.get_untracked();
            paused.set(next);
            cx.emit(VideoFrameEvent::Pause(next));
        })
        .size(move || touch_height(space::S6))
        .items_center()
        .justify_center()
        .rounded(radius::KEY)
        .border(stroke::HAIRLINE)
        .border_color(color::inverse_line)
        .bg(color::inverse)
        .text_color(color::inverse_foreground)
        .hover(|s| s.bg(color::accent).text_color(color::accent_foreground))
        .focus_visible(|s| s.border_color(color::ring))
        .child(dynamic(move || {
            if paused.get() {
                icon().glyph(IconGlyph::Play).size(Size::Small).into_element()
            } else {
                view().flex_row().gap(space::S1).children((0..2).map(|_| view().w(stroke::BORDER).h(space::S3).bg(color::inverse_foreground)).collect::<Vec<_>>()).into_element()
            }
        }));
    view()
        .w_full()
        .p(move || if bare() { space::S0 } else { space::S2 })
        .rounded(radius::MICRO)
        .bg(move || if bare() { AdaptiveColor::TRANSPARENT } else { color::inverse() })
        .child(
            view()
                .relative()
                .w_full()
                .aspect_ratio(16.0 / 9.0)
                .overflow_hidden()
                .bg(color::inverse)
                .child(
                    video(move || props.src.get().to_string())
                        .absolute()
                        .inset(space::S0)
                        .paused(paused)
                        .muted(true)
                        .repeat(true)
                        .on_progress(move |p: &VideoProgress| {
                            at.set(p.current_time);
                            if p.duration > 0.0 {
                                animate(&played, p.current_time / p.duration, motion::TICK, motion::LINEAR);
                            }
                        }),
                )
                .child(view().absolute().top(space::S2).left(space::S2).child(tag(text(props.title))))
                .child(
                    view()
                        .absolute()
                        .top(space::S2)
                        .right(space::S2)
                        .flex_row()
                        .items_center()
                        .gap(space::S1)
                        .px(space::S1)
                        .bg(color::inverse)
                        .child(view().size(space::S1).rounded(radius::PILL).bg(move || if paused.get() { color::inverse_line() } else { color::inverse_accent() }).bind_opacity(&blink))
                        .child(typeset(text(move || if paused.get() { props.paused.get() } else { props.live.get() }), text::MICRO).text_color(color::inverse_foreground)),
                )
                .child(view().absolute().left(space::S2).bottom(space::S2).child(key))
                .child(view().absolute().right(space::S2).bottom(space::S3).child(tag(text(move || SharedString::from(props.timecode.with(|t| t.replace("{t}", &timecode(at.get()))))))))
                .child(view().absolute().left(space::S0).right(space::S0).bottom(space::S0).h(stroke::BORDER).bg(color::inverse_accent).origin_left().bind_transform(TransformKind::ScaleX, &played)),
        )
}
