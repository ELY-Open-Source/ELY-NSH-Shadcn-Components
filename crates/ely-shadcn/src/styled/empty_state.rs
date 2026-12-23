//! 0083 EmptyState: what stands where there is nothing yet: an icon, a title, a description and a first step.

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{
        button::{ButtonVariant, button},
        icon::{IconGlyph, icon},
        text::typeset,
    },
    tokens::{TypeStyle, color, radius, size, space, text},
};

/// The look of an [`EmptyState`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum EmptyStateVariant {
    /// Centered, for a page or a large card.
    #[default]
    Default,
    /// The icon beside the words, for a panel or a list.
    Inline,
}

/// The props of [`EmptyState`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmptyStateProps {
    /// The icon of what is missing.
    #[prop(default = IconGlyph::Folder)]
    pub glyph: Prop<IconGlyph>,
    /// The title.
    pub title: Prop<SharedString>,
    /// The description under it; empty shows none.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The button's label; empty shows no button.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<EmptyStateVariant>,
}

/// What an [`EmptyState`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EmptyStateEvent {
    /// The button was pressed.
    Action,
}

/// The widest the words get: 384 pt.
const MEASURE: f32 = space::S16.0 * 6.0;

/// An icon on a quiet tile with words and a button, centered or beside it.
#[component]
pub fn EmptyState(props: EmptyStateProps, cx: Scope<EmptyStateEvent>) -> impl IntoElement {
    let tile = move || view().size(size::CONTROL_LARGE).flex_shrink(0.0).items_center().justify_center().rounded(radius::LG).bg(color::muted).text_color(color::foreground).child(icon().glyph(props.glyph));
    let title = move |style: TypeStyle| typeset(text(props.title), TypeStyle { weight: text::LABEL.weight, ..style }).text_color(color::foreground);
    let body = move || (!props.body.with(|b| b.is_empty())).then(|| typeset(text(props.body), text::BODY).text_color(color::muted_foreground));
    let action = move |look: ButtonVariant, size: Size| {
        let button = move || button().label(props.action).variant(look).size(size).on_press(move || cx.emit(EmptyStateEvent::Action));
        (!props.action.with(|a| a.trim().is_empty())).then(button)
    };
    dynamic(move || match props.variant.get() {
        EmptyStateVariant::Default => view()
            .flex_shrink(1.0)
            .min_h(auto())
            .items_center()
            .gap(space::S6)
            .px(space::S6)
            .py(space::S12)
            .child(
                view()
                    .items_center()
                    .gap(space::S2)
                    .max_w(px(MEASURE))
                    .child(tile().mb(space::S2))
                    .child(title(text::H3).text_center())
                    .child(dynamic(move || body().map(|b| b.text_center()))),
            )
            .child(dynamic(move || action(ButtonVariant::Default, Size::Default))),
        EmptyStateVariant::Inline => view().flex_shrink(1.0).min_h(auto()).flex_row().items_start().gap(space::S4).p(space::S4).child(tile()).child(
            view()
                .flex_1()
                .min_w(space::S0)
                .items_start()
                .gap(space::S3)
                .child(view().max_w(px(MEASURE)).gap(space::S0_5).child(title(text::BODY)).child(dynamic(body)))
                .child(dynamic(move || action(ButtonVariant::Outline, Size::Small))),
        ),
    })
}
