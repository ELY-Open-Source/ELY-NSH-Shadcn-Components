//! 0108 Panel: a card with a title row over its body.

use nsh_core::prelude::*;

use crate::{
    styled::{look::{self, says}, text::typeset},
    tokens::{color, size, space, stroke, text},
};

/// The look of a [`Panel`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PanelVariant {
    /// A card, a rule under its title row.
    #[default]
    Default,
    /// A card whose title row has a quiet fill, as the head of a table.
    Filled,
    /// A quiet fill without a border, for a panel inside another surface.
    Muted,
}

/// The props of [`Panel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PanelProps {
    /// The title; screen readers name the panel by it.
    pub title: Prop<SharedString>,
    /// A short readout across from the title; empty shows none.
    #[prop(default)]
    pub meta: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PanelVariant>,
    /// The body.
    pub children: Prop<Children>,
}

/// A panel as wide as its container.
#[component]
pub fn Panel(props: PanelProps) -> impl IntoElement {
    let muted = move || props.variant.get() == PanelVariant::Muted;
    let filled = move || props.variant.get() == PanelVariant::Filled;
    let meta = move || typeset(text(props.meta).number_of_lines(1), text::BODY).max_w(relative(0.5)).tabular_nums().text_color(color::muted_foreground);
    let head = view()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(space::S4)
        .h(size::HEADER)
        .px(space::S4)
        .border_b(stroke::BORDER)
        .border_color(move || if muted() { AdaptiveColor::TRANSPARENT } else { color::border() })
        .bg(move || if filled() { color::muted() } else { AdaptiveColor::TRANSPARENT })
        .child(typeset(text(props.title).number_of_lines(1), text::LABEL).flex_shrink(1.0).role(AccessibilityRole::Header))
        .child(when(move || props.meta.with(|m| says(m)), meta));
    look::card(view())
        .role(AccessibilityRole::Group)
        .label(props.title)
        .w_full()
        .overflow_hidden()
        .style_when(muted, |s| s.bg(color::muted).border_color(|| AdaptiveColor::TRANSPARENT).shadow_none())
        .child(head)
        .child(view().gap(space::S3).p(space::S4).pt(move || if muted() { space::S0 } else { space::S4 }).child(props.children))
}
