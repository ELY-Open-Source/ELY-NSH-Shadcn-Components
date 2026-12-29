//! 0048 PowerToggle: a round power button that fills from its middle as it turns on, its state in words beside it.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::live_slop,
    motion::{spring, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        look::{dimmed, raised, ringed},
        text::typeset,
    },
    tokens::{color, motion, opacity, radius, shadow, space, stroke, text},
};

/// The props of [`PowerToggle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PowerToggleProps {
    /// What screen readers call the button.
    pub label: Prop<SharedString>,
    /// The state word beside the button while on.
    #[prop(default)]
    pub on: Prop<SharedString>,
    /// The state word beside the button while off.
    #[prop(default)]
    pub off: Prop<SharedString>,
    /// On or off; the button keeps what was pressed until the app sets another value.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The diameter: 32, 48 or 64 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`PowerToggle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PowerToggleEvent {
    /// It was pressed: the value it asks for.
    Change(bool),
}

/// The button's diameter and the size of its glyph at `size`.
fn metrics(size: Size) -> (Points, Size) {
    match size {
        Size::Small => (space::S8, Size::Small),
        Size::Default => (space::S12, Size::Default),
        Size::Large => (space::S16, Size::Large),
    }
}

/// A press or Space turns it on or off; the fill springs out from under the glyph.
#[component]
pub fn PowerToggle(props: PowerToggleProps, cx: Scope<PowerToggleEvent>) -> impl IntoElement {
    let on = signal(props.checked.get_untracked());
    effect(move || on.set(props.checked.get()));
    let side = move || metrics(props.size.get()).0;
    let fill = animated_value(if on.get_untracked() { 1.0 } else { 0.0 });
    effect(move || spring(&fill, if on.get() { 1.0 } else { 0.0 }, motion::SNAP));
    let button = nsh_base::toggle()
        .pressed(move || on.get())
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.label.get()))
        .on_change(move |next: &bool| {
            on.set(*next);
            cx.emit(PowerToggleEvent::Change(*next));
        })
        .hit_slop(move || live_slop(props.disabled.get(), nsh_core::Size::new(side(), side())))
        .group()
        .size(side)
        .items_center()
        .justify_center()
        .rounded(radius::FULL)
        .border(stroke::BORDER)
        .border_color(color::input)
        .bg(raised)
        .shadow(shadow::XS)
        .text_color(move || if on.get() { color::primary_foreground() } else { color::muted_foreground() })
        .hover(|s| s.bg(color::accent))
        .focus_visible(ringed)
        .child(view().absolute().inset(-stroke::BORDER).rounded(radius::FULL).bg(color::primary).group_hover(|s| s.bg(|| color::primary().opacity(opacity::HOVER))).bind_transform(TransformKind::Scale, &fill))
        .child(icon().glyph(IconGlyph::Power).size(move || metrics(props.size.get()).1));
    let state = view()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .child(state_transition(view()).size(space::S2).rounded(radius::FULL).bg(move || if on.get() { color::success() } else { color::input() }))
        .child(typeset(text(move || if on.get() { props.on.get() } else { props.off.get() }), text::LABEL).text_color(move || if on.get() { color::foreground() } else { color::muted_foreground() }));
    view().flex_row().items_center().gap(space::S3).style_when(move || props.disabled.get(), dimmed).child(state_transition(button)).child(state)
}
