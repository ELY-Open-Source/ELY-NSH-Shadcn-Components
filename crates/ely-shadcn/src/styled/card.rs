//! 0109 Card: a module card with a meta line, title, body and an action key; the pointer pulls four vermilion corner brackets in onto it (reference image 7 mode cards, image 6 agent cards).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        button::{ButtonVariant, button},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`Card`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CardVariant {
    /// Card face in a hairline frame.
    #[default]
    Outline,
    /// Ink face, bone type.
    Ink,
    /// Card face with a vermilion rail down its left side.
    Rail,
}

/// The props of [`Card`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardProps {
    /// The title, upper case.
    pub title: Prop<SharedString>,
    /// The line under the title.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The readout above the title; empty shows none.
    #[prop(default)]
    pub meta: Prop<SharedString>,
    /// The action key's legend; empty shows no key.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CardVariant>,
    /// Content between the body and the key.
    pub children: Prop<Children>,
}

/// What a [`Card`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CardEvent {
    /// The action key was pressed.
    Action,
}

/// `e` set on one corner of the card, drawn along its two outer sides.
fn bracket<E: Styled>(e: E, top: bool, left: bool) -> E {
    let e = if top { e.top(-stroke::BORDER).border_t(stroke::BORDER) } else { e.bottom(-stroke::BORDER).border_b(stroke::BORDER) };
    if left { e.left(-stroke::BORDER).border_l(stroke::BORDER) } else { e.right(-stroke::BORDER).border_r(stroke::BORDER) }
}

/// A card; the brackets close in from 8 pt out over `BASE` while the pointer is on it.
#[component]
pub fn Card(props: CardProps, cx: Scope<CardEvent>) -> impl IntoElement {
    let variant = props.variant;
    let ink = move || variant.get() == CardVariant::Ink;
    let near = animated_value(0.0);
    let corner = move |top: bool, left: bool| {
        let (dx, dy) = (if left { -space::S2.0 } else { space::S2.0 }, if top { -space::S2.0 } else { space::S2.0 });
        bracket(view().absolute().size(space::S3), top, left)
            .border_color(color::accent)
            .bind_opacity(&near)
            .bind_transform(TransformKind::TranslateX, &near.interpolate(&[0.0, 1.0], &[dx, 0.0]))
            .bind_transform(TransformKind::TranslateY, &near.interpolate(&[0.0, 1.0], &[dy, 0.0]))
    };
    view()
        .relative()
        .w_full()
        .gap(space::S2)
        .p(space::S4)
        .rounded(radius::MICRO)
        .border(stroke::HAIRLINE)
        .border_l(move || if variant.get() == CardVariant::Rail { stroke::BORDER * 2.0 } else { stroke::HAIRLINE })
        .border_color(move || if variant.get() == CardVariant::Rail { color::accent() } else { color::foreground() })
        .bg(move || if ink() { color::inverse() } else { color::card() })
        .on_mouse_enter(move |_: &MouseEvent| animate(&near, 1.0, motion::BASE, motion::OUT))
        .on_mouse_leave(move |_: &MouseEvent| animate(&near, 0.0, motion::BASE, motion::OUT))
        .child(corner(true, true))
        .child(corner(true, false))
        .child(corner(false, true))
        .child(corner(false, false))
        .child(dynamic(move || (!props.meta.with(|m| m.is_empty())).then(|| typeset(text(props.meta), text::MICRO).text_color(move || if ink() { color::inverse_accent() } else { color::accent() }))))
        .child(typeset(text(props.title), text::TITLE).text_color(move || if ink() { color::inverse_foreground() } else { color::foreground() }))
        .child(typeset(text(props.body), text::BODY).text_color(move || if ink() { color::inverse_foreground() } else { color::muted_foreground() }))
        .child(props.children)
        .child(dynamic(move || {
            (!props.action.with(|a| a.is_empty())).then(|| {
                button().label(props.action).variant(if ink() { ButtonVariant::Accent } else { ButtonVariant::Outline }).size(Size::Small).on_press(move || cx.emit(CardEvent::Action)).self_start()
            })
        }))
}
