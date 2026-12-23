//! 0110 Frame: a quiet border around an embedded preview, with an optional tag over it.

use nsh_core::prelude::*;

use crate::{
    styled::{look::says, text::typeset},
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`Frame`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FrameVariant {
    /// A border over the page.
    #[default]
    Default,
    /// A quiet fill without a border.
    Muted,
}

/// The props of [`Frame`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FrameProps {
    /// A small line over the content: what it shows or where it is from; empty shows none.
    #[prop(default)]
    pub tag: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FrameVariant>,
    /// What it frames.
    pub children: Prop<Children>,
}

/// A frame as wide as its container; its content stands 16 pt from its edges.
#[component]
pub fn Frame(props: FrameProps) -> impl IntoElement {
    let muted = move || props.variant.get() == FrameVariant::Muted;
    view()
        .w_full()
        .gap(space::S3)
        .p(space::S4)
        .rounded(radius::XL)
        .border(stroke::BORDER)
        .border_color(move || if muted() { AdaptiveColor::TRANSPARENT } else { color::border() })
        .bg(move || if muted() { color::muted() } else { AdaptiveColor::TRANSPARENT })
        .child(when(
            move || props.tag.with(|t| says(t)),
            move || typeset(text(props.tag).number_of_lines(1), text::CAPTION).text_color(color::muted_foreground),
        ))
        .child(props.children)
}
