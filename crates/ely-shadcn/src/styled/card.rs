//! 0109 Card: a titled surface with a line of description, content and an action.

use nsh_core::prelude::*;

use crate::{
    motion::state_transition,
    styled::{
        button::{ButtonVariant, button},
        look::{self, says},
        text::typeset,
    },
    tokens::{color, space, text},
};

/// The look of a [`Card`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CardVariant {
    /// The card surface.
    #[default]
    Default,
    /// A quiet fill, for a card inside another surface.
    Muted,
    /// Filled in the primary color, for the one card that matters.
    Primary,
}

/// The props of [`Card`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardProps {
    /// The title.
    pub title: Prop<SharedString>,
    /// The line under the title.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// A short readout across from the title; empty shows none.
    #[prop(default)]
    pub meta: Prop<SharedString>,
    /// The action button's label; empty shows no button.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CardVariant>,
    /// Content between the description and the action.
    pub children: Prop<Children>,
}

/// What a [`Card`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CardEvent {
    /// The action was pressed.
    Action,
}

/// The fill, title and secondary text colors of `variant`.
fn colors(variant: CardVariant) -> (AdaptiveColor, AdaptiveColor, AdaptiveColor) {
    match variant {
        CardVariant::Default => (color::card(), color::card_foreground(), color::muted_foreground()),
        CardVariant::Muted => (color::muted(), color::foreground(), color::muted_foreground()),
        CardVariant::Primary => (color::primary(), color::primary_foreground(), color::primary_foreground()),
    }
}

/// A card; its parts stand 24 pt from its edges and from each other.
#[component]
pub fn Card(props: CardProps, cx: Scope<CardEvent>) -> impl IntoElement {
    let variant = props.variant;
    let filled = move || variant.get() == CardVariant::Primary;
    let quiet = move || colors(variant.get()).2;
    state_transition(look::card(view()))
        .w_full()
        .gap(space::S6)
        .p(space::S6)
        .bg(move || colors(variant.get()).0)
        .style_when(move || variant.get() != CardVariant::Default, |s| s.shadow_none().border_color(AdaptiveColor::TRANSPARENT))
        .child(
            view()
                .gap(space::S2)
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(space::S4)
                        .child(typeset(text(props.title), text::TITLE).line_height(text::TITLE.size).flex_shrink(1.0).role(AccessibilityRole::Header).text_color(move || colors(variant.get()).1))
                        .child(dynamic(move || (props.meta.with(|m| says(m))).then(|| typeset(text(props.meta).number_of_lines(1), text::CAPTION).max_w(relative(0.5)).tabular_nums().text_color(quiet)))),
                )
                .child(dynamic(move || (props.body.with(|b| says(b))).then(|| typeset(text(props.body), text::BODY).text_color(quiet)))),
        )
        .child(props.children)
        .child(dynamic(move || {
            (props.action.with(|a| says(a))).then(|| {
                view().flex_row().child(
                    button()
                        .label(props.action)
                        .variant(move || if filled() { ButtonVariant::Secondary } else { ButtonVariant::Outline })
                        .on_press(move || cx.emit(CardEvent::Action)),
                )
            })
        }))
}
