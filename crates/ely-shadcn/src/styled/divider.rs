//! 0103 Divider: a rule between sections, across or down, with an optional label in its middle.

use nsh_core::prelude::*;

use crate::{
    styled::{look::says, text::typeset},
    tokens::{color, space, stroke, text},
};

/// The direction of a [`Divider`]; `horizontal` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DividerVariant {
    /// A rule across, between sections one over the other.
    #[default]
    Horizontal,
    /// A rule down, between items in a row.
    Vertical,
}

/// The props of [`Divider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DividerProps {
    /// The label in the middle of a horizontal rule; empty shows none, screen readers hear it as a heading.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The direction.
    #[prop(default)]
    pub variant: Prop<DividerVariant>,
}

/// A rule; one without a label is hidden from screen readers.
#[component]
pub fn Divider(props: DividerProps) -> impl IntoElement {
    let down = move || props.variant.get() == DividerVariant::Vertical;
    let named = computed(move || !down() && props.label.with(|l| says(l)));
    let rule = || view().flex_1().min_w(space::S4).h(stroke::BORDER).bg(color::border);
    let label = move || typeset(text(props.label).number_of_lines(1), text::BODY).flex_shrink(1.0).text_color(color::muted_foreground);
    view()
        .accessible(named)
        .role(move || if named.get() { AccessibilityRole::Header } else { AccessibilityRole::None })
        .label(props.label)
        .flex_row()
        .items_center()
        .gap(space::S3)
        .style_when(move || !down(), |s| s.w_full())
        .style_when(down, |s| s.w(stroke::BORDER).flex_shrink_0().self_stretch().min_h(space::S4).bg(color::border))
        .child(when(move || !down(), rule))
        .child(when(named, move || vec![label().into_element(), rule().into_element()]))
}
