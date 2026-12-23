//! 0123 FieldSet: fields that belong together under one heading, on the page or in a card.

use nsh_core::prelude::*;

use crate::{
    styled::{look::dimmed, text::typeset},
    tokens::{TypeStyle, color, radius, space, stroke, text},
};

/// The look of a [`FieldSet`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FieldSetVariant {
    /// On the page.
    #[default]
    Default,
    /// Inside a border, to set it apart from the fields around it.
    Card,
}

/// The props of [`FieldSet`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldSetProps {
    /// The heading; screen readers name the group by it.
    pub legend: Prop<SharedString>,
    /// A line under the heading; empty shows none.
    #[prop(default)]
    pub note: Prop<SharedString>,
    /// The fields fade and take no input; the heading and its line stay readable, so that the line can say why.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FieldSetVariant>,
    /// The fields, 24 pt apart.
    pub children: Prop<Children>,
}

/// Presses do not reach disabled fields, and the keyboard focus is sent away from them.
#[component]
pub fn FieldSet(props: FieldSetProps) -> impl IntoElement {
    let disabled = props.disabled;
    let card = move || props.variant.get() == FieldSetVariant::Card;
    let heading = TypeStyle { weight: text::LABEL.weight, ..text::TITLE };
    let fields = element_ref();
    fields.on_focus_in(move || {
        if disabled.get_untracked() {
            dismiss_keyboard();
        }
    });
    view()
        .role(AccessibilityRole::Group)
        .label(props.legend)
        .disabled(disabled)
        .w_full()
        .gap(space::S6)
        .style_when(card, |s| s.p(space::S6).rounded(radius::XL).border(stroke::BORDER).border_color(color::border).bg(color::card))
        .child(
            view()
                .gap(space::S1_5)
                .child(typeset(text(props.legend), heading).text_color(color::foreground))
                .child(dynamic(move || (!props.note.with(|n| n.is_empty())).then(|| typeset(text(props.note), text::BODY).text_color(color::muted_foreground)))),
        )
        .child(
            view()
                .element_ref(&fields)
                .gap(space::S6)
                .pointer_events(move || if disabled.get() { PointerEvents::None } else { PointerEvents::Auto })
                .style_when(move || disabled.get(), dimmed)
                .child(props.children),
        )
}
