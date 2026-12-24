//! 0073 Badge: a small rounded status mark, and a live look with a pulsing dot.

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{look::says, text::typeset},
    tokens::{TypeStyle, color, motion, opacity, radius, space, stroke, text},
};

/// The look of a [`Badge`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BadgeVariant {
    /// Filled in the primary color.
    #[default]
    Default,
    /// A quiet fill.
    Secondary,
    /// Filled in the destructive color.
    Destructive,
    /// A border over the page.
    Outline,
    /// A border and a green dot that pulses.
    Live,
}

/// The props of [`Badge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BadgeProps {
    /// The word or count.
    pub label: Prop<SharedString>,
    /// What screen readers say in its place; empty reads the label.
    #[prop(default)]
    pub announce: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BadgeVariant>,
    /// The height: 18, 22 or 26 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The room above and below the words, beside them, and their type at `size`.
fn metrics(size: Size) -> (Points, Points, TypeStyle) {
    let caption = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };
    match size {
        Size::Small => (space::S0, space::S1_5, caption),
        Size::Default => (space::S0_5, space::S2, caption),
        Size::Large => (space::S0_5, space::S2_5, text::LABEL),
    }
}

/// The fill, border and text colors of `variant`.
fn colors(variant: BadgeVariant) -> (AdaptiveColor, AdaptiveColor, AdaptiveColor) {
    let clear = AdaptiveColor::TRANSPARENT;
    match variant {
        BadgeVariant::Default => (color::primary(), clear, color::primary_foreground()),
        BadgeVariant::Secondary => (color::secondary(), clear, color::secondary_foreground()),
        BadgeVariant::Destructive => (color::destructive_fill(), clear, color::destructive_foreground()),
        BadgeVariant::Outline | BadgeVariant::Live => (clear, color::border(), color::foreground()),
    }
}

/// A badge; the live dot pulses over `PULSE` unless motion is reduced.
#[component]
pub fn Badge(props: BadgeProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let live = move || variant.get() == BadgeVariant::Live;
    let pulse = animated_value(1.0);
    effect(move || {
        if live() && !reduce_motion() {
            pulse.keyframes([Keyframe::new(1.0), Keyframe::new(opacity::LOW), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).infinite());
        } else {
            pulse.set(1.0);
        }
    });
    let pill = view()
        .accessible(true)
        .label(move || if props.announce.with(|a| says(a)) { props.announce.get() } else { props.label.get() })
        .flex_row()
        .items_center()
        .max_w(relative(1.0))
        .gap(space::S1_5)
        .py(move || metrics(size.get()).0)
        .px(move || metrics(size.get()).1)
        .rounded(radius::FULL)
        .border(stroke::BORDER)
        .border_color(move || colors(variant.get()).1)
        .bg(move || colors(variant.get()).0)
        .child(dynamic(move || live().then(|| view().size(space::S1_5).rounded(radius::FULL).bg(color::success).bind_opacity(&pulse))))
        .child(dynamic(move || typeset(text(props.label).number_of_lines(1), metrics(size.get()).2).flex_shrink(1.0).text_color(move || colors(variant.get()).2)));
    // Hugs its words in a column without leaving the middle of a row.
    view().items_start().max_w(relative(1.0)).child(pill)
}
