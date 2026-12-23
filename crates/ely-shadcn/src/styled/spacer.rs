//! 0102 Spacer: room that grows to push its neighbors apart, empty or with a line that leads from one to the other.

use nsh_core::prelude::*;

use crate::{
    Size,
    tokens::{color, space, stroke},
};

/// The look of a [`Spacer`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SpacerVariant {
    /// Nothing drawn.
    #[default]
    Default,
    /// A line across a row's room, leading the eye from a name to its value.
    Line,
}

/// The props of [`Spacer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpacerProps {
    /// The look.
    #[prop(default)]
    pub variant: Prop<SpacerVariant>,
    /// The least room it keeps: 4, 8 or 16 pt; it grows to fill the rest.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The least room at `size`.
fn least(size: Size) -> Points {
    match size {
        Size::Small => space::S1,
        Size::Default => space::S2,
        Size::Large => space::S4,
    }
}

/// Room that grows to fill its row or column.
#[component]
pub fn Spacer(props: SpacerProps) -> impl IntoElement {
    let line = move || props.variant.get() == SpacerVariant::Line;
    view()
        .flex_grow(1.0)
        .self_stretch()
        .min_w(move || least(props.size.get()))
        .min_h(move || least(props.size.get()))
        .justify_center()
        .px(move || if line() { least(props.size.get()) } else { space::S0 })
        .child(when(line, || view().w_full().h(stroke::BORDER).bg(color::border)))
}
