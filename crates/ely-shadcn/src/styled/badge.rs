//! 0073 Badge: a small status mark in ink, vermilion or hairline, and a live look with a pulsing LED (reference image 7 [LIVE] tags, image 2 status chips).

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::text::typeset,
    tokens::{TypeStyle, color, dot, motion, radius, space, stroke, text},
};

/// The look of a [`Badge`]; `ink` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BadgeVariant {
    /// Ink block, bone type.
    #[default]
    Ink,
    /// Vermilion block, bone type.
    Accent,
    /// Hairline frame, ink type (image 7 [M5]).
    Outline,
    /// Hairline frame with a vermilion LED that pulses (image 7 [LIVE]).
    Live,
}

/// The props of [`Badge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BadgeProps {
    /// The word or count, shown upper case.
    pub label: Prop<SharedString>,
    /// What screen readers say in its place; empty reads the label.
    #[prop(default)]
    pub announce: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BadgeVariant>,
    /// The height: 16, 12 or 20 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The height and type at `size`.
fn metrics(size: Size) -> (Points, TypeStyle) {
    match size {
        Size::Small => (space::S3, text::MICRO),
        Size::Default => (space::S4, text::MICRO),
        Size::Large => (space::S4 + space::S1, text::LABEL),
    }
}

/// A badge; the live LED pulses over `PULSE` until motion is reduced.
#[component]
pub fn Badge(props: BadgeProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let pulse = animated_value(1.0);
    effect(move || {
        if variant.get() == BadgeVariant::Live && !reduce_motion() {
            pulse.keyframes([Keyframe::new(1.0), Keyframe::new(0.2), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).infinite());
        } else {
            pulse.set(1.0);
        }
    });
    view()
        .accessible(true)
        .label(move || if props.announce.with(|a| a.is_empty()) { props.label.get() } else { props.announce.get() })
        .flex_row()
        .items_center()
        .gap(space::S1)
        .h(move || metrics(size.get()).0)
        .px(space::S1)
        .rounded(radius::KEY)
        .border(stroke::HAIRLINE)
        .border_color(move || match variant.get() {
            BadgeVariant::Accent => color::accent(),
            _ => color::foreground(),
        })
        .bg(move || match variant.get() {
            BadgeVariant::Ink => color::foreground(),
            BadgeVariant::Accent => color::accent(),
            _ => color::card(),
        })
        .child(dynamic(move || (variant.get() == BadgeVariant::Live).then(|| view().size(dot::DIAMETER).rounded(radius::PILL).bg(color::accent).bind_opacity(&pulse))))
        .child(dynamic(move || {
            typeset(text(props.label).number_of_lines(1), metrics(size.get()).1).uppercase().text_color(move || match variant.get() {
                BadgeVariant::Ink => color::background(),
                BadgeVariant::Accent => color::accent_foreground(),
                _ => color::foreground(),
            })
        }))
}
