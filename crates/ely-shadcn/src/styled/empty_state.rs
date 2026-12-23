//! 0083 EmptyState: a registration plate with corner marks and a reticle that sends out a sonar square, a title, a line and a key to start (reference image 7 crosshair marks, image 1 frame corners).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    styled::{
        button::{ButtonVariant, button},
        text::typeset,
    },
    tokens::{color, dot, motion, radius, space, stroke, text},
};

/// The look of an [`EmptyState`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum EmptyStateVariant {
    /// The plate above the words, centered.
    #[default]
    Default,
    /// A small plate beside the words, for a panel.
    Inline,
}

/// The props of [`EmptyState`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmptyStateProps {
    /// The title, shown upper case.
    pub title: Prop<SharedString>,
    /// The line under it.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The key's legend; empty shows no key.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<EmptyStateVariant>,
}

/// What an [`EmptyState`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EmptyStateEvent {
    /// The key was pressed.
    Action,
}

/// `e` pinned to a corner of the plate, ruled on its two outer sides.
fn place<E: Styled>(e: E, top: bool, left: bool) -> E {
    let e = if top { e.top(space::S0).border_t(stroke::BORDER) } else { e.bottom(space::S0).border_b(stroke::BORDER) };
    if left { e.left(space::S0).border_l(stroke::BORDER) } else { e.right(space::S0).border_r(stroke::BORDER) }
}

/// `e` with its children at the start when `inline`, else centered.
fn align<E: Styled>(e: E, inline: bool) -> E {
    if inline { e.items_start() } else { e.items_center() }
}

/// Nothing to show yet; the reticle's square spreads and fades over `PULSE` until motion is reduced.
#[component]
pub fn EmptyState(props: EmptyStateProps, cx: Scope<EmptyStateEvent>) -> impl IntoElement {
    let inline = move || props.variant.get() == EmptyStateVariant::Inline;
    let sonar = animated_value(0.0);
    if !reduce_motion() {
        sonar.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE * 2.0).infinite());
    }
    let plate = move || {
        let side = if inline() { space::S16 } else { space::S16 * 2.0 };
        let corner = move |top: bool, left: bool| place(view().absolute().size(space::S3).border_color(color::foreground), top, left);
        view()
            .relative()
            .size(side)
            .items_center()
            .justify_center()
            .child(corner(true, true))
            .child(corner(true, false))
            .child(corner(false, true))
            .child(corner(false, false))
            .child(view().absolute().size(side / 2.0).border(stroke::BORDER).border_color(color::primary).bind_transform(TransformKind::Scale, &sonar.interpolate(&[0.0, 1.0], &[0.3, 1.6])).bind_opacity(&sonar.interpolate(&[0.0, 1.0], &[1.0, 0.0])))
            .child(view().absolute().w(side / 2.0).h(stroke::BORDER).bg(color::muted_foreground))
            .child(view().absolute().h(side / 2.0).w(stroke::BORDER).bg(color::muted_foreground))
            .child(view().size(dot::DIAMETER * 2.0).rounded(radius::FULL).bg(color::primary))
    };
    let words = move || {
        align(view().gap(space::S2), inline())
            .child(typeset(text(props.title), text::TITLE).text_color(color::foreground))
            .child(typeset(text(props.body), text::BODY).max_w(space::S16 * 5.0).text_color(color::muted_foreground))
            .child(dynamic(move || (!props.action.with(|a| a.is_empty())).then(|| button().label(props.action).variant(ButtonVariant::Default).size(Size::Default).on_press(move || cx.emit(EmptyStateEvent::Action)))))
    };
    dynamic(move || {
        if inline() {
            view().flex_row().items_center().max_w(relative(1.0)).gap(space::S4).p(space::S4).child(plate()).child(words().flex_shrink(1.0)).into_element()
        } else {
            view().items_center().max_w(relative(1.0)).gap(space::S6).p(space::S8).child(plate()).child(words()).into_element()
        }
    })
}
