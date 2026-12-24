//! 0075 StatusDot: a small mark and a word for whether someone or something is there, each state in its own shape.

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{look::says, text::typeset},
    tokens::{TypeStyle, color, motion, opacity, radius, space, stroke, text},
};

/// The state a [`StatusDot`] shows; `online` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum StatusDotVariant {
    /// A full green dot that pulses slowly.
    #[default]
    Online,
    /// A yellow dot, half filled.
    Idle,
    /// A red dot with a bar across it.
    Busy,
    /// An empty ring.
    Offline,
}

/// The props of [`StatusDot`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatusDotProps {
    /// The word for the state; screen readers hear it.
    pub label: Prop<SharedString>,
    /// The state.
    #[prop(default)]
    pub variant: Prop<StatusDotVariant>,
    /// The dot: 6, 8 or 12 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The side of the dot and the type of the word at `size`.
fn metrics(size: Size) -> (Points, TypeStyle) {
    match size {
        Size::Small => (space::S1_5, text::CAPTION),
        Size::Default => (space::S2, text::BODY),
        Size::Large => (space::S3, text::BODY),
    }
}

/// The mark of `variant`, `side` across: a disc, a half, a bar on a disc, or a ring.
pub(crate) fn mark(variant: StatusDotVariant, side: Points) -> View {
    let dot = view().size(side).flex_shrink(0.0).rounded(radius::FULL);
    match variant {
        StatusDotVariant::Online => dot.bg(color::success),
        StatusDotVariant::Idle => dot.border(stroke::BORDER).border_color(color::warning).overflow_hidden().justify_end().child(view().h(relative(0.5)).bg(color::warning)),
        StatusDotVariant::Busy => dot.bg(color::destructive_fill).items_center().justify_center().child(view().w(relative(0.5)).h(stroke::LINE).bg(color::destructive_foreground)),
        StatusDotVariant::Offline => dot.border(stroke::BORDER).border_color(color::muted_foreground),
    }
}

/// A dot and its word; only the online dot pulses, over `PULSE`, and not while motion is reduced.
#[component]
pub fn StatusDot(props: StatusDotProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let pulse = animated_value(1.0);
    effect(move || {
        if variant.get() == StatusDotVariant::Online && !reduce_motion() {
            pulse.keyframes([Keyframe::new(1.0), Keyframe::new(opacity::LOW), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).infinite());
        } else {
            pulse.set(1.0);
        }
    });
    let side = move || metrics(size.get()).0;
    let mark = dynamic(move || mark(variant.get(), side()).bind_opacity(&pulse));
    view()
        .accessible(true)
        .label(props.label)
        .flex_row()
        .items_center()
        .gap(space::S2)
        .flex_shrink(1.0)
        .min_h(auto())
        .child(mark)
        .child(dynamic(move || {
            props.label.with(|l| says(l)).then(|| {
                typeset(text(props.label).number_of_lines(1), metrics(size.get()).1)
                    .flex_shrink(1.0)
                    .text_color(move || if variant.get() == StatusDotVariant::Offline { color::muted_foreground() } else { color::foreground() })
            })
        }))
}
