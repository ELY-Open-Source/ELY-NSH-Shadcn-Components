//! 0092 AspectRatio: a box that keeps its width-to-height ratio at any width.

use nsh_core::prelude::*;

use crate::{
    styled::{
        badge::{BadgeVariant, badge},
        image::shape,
        look::says,
    },
    tokens::{color, radius, space},
};

/// The look of an [`AspectRatio`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AspectRatioVariant {
    /// Rounded corners over a muted ground, the label in the top left.
    #[default]
    Default,
    /// The ratio alone: no corners, no ground, no label.
    Plain,
}

/// The props of [`AspectRatio`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AspectRatioProps {
    /// Width over height; 16 over 9 where it is no number over 0.
    #[prop(default = WIDE)]
    pub ratio: Prop<f32>,
    /// A badge in the corner, not shown in the plain look; empty shows none.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AspectRatioVariant>,
    /// What fills the box.
    pub children: Prop<Children>,
}

/// Sixteen over nine.
const WIDE: f32 = 16.0 / 9.0;

/// A box as wide as its container and as high as `ratio` says; its children are clipped to it.
#[component]
pub fn AspectRatio(props: AspectRatioProps) -> impl IntoElement {
    let plain = move || props.variant.get() == AspectRatioVariant::Plain;
    view()
        .relative()
        .w_full()
        .aspect_ratio(move || shape(props.ratio.get(), WIDE))
        .overflow_hidden()
        .rounded(move || if plain() { radius::NONE } else { radius::LG })
        .bg(move || if plain() { AdaptiveColor::TRANSPARENT } else { color::muted() })
        .child(view().size_full().child(props.children))
        .child(when(
            move || !plain() && props.label.with(|l| says(l)),
            move || view().absolute().top(space::S2).left(space::S2).child(badge().label(props.label).variant(BadgeVariant::Secondary)),
        ))
}
