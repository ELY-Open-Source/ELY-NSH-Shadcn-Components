//! 0198 Overlay: a scrim laid over one region while it is busy, its spinner, message and a cancel key, the rest of the screen still usable (reference image 10 hatching, image 8 readout windows).

use nsh_core::prelude::*;

use crate::{
    ButtonVariant, Size, SpinnerVariant, button, spinner,
    styled::{dialog::hatched, text::typeset},
    tokens::{color, radius, space, stroke, text},
};

/// The look of an [`Overlay`]; `dim` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum OverlayVariant {
    /// The region dimmed under a translucent ground.
    #[default]
    Dim,
    /// The region hatched over, as the dialogs' backdrop.
    Hatch,
}

/// The props of [`Overlay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OverlayProps {
    /// Laid over while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// What is going on.
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// The line under it.
    #[prop(default)]
    pub detail: Prop<SharedString>,
    /// The cancel key; empty shows none.
    #[prop(default)]
    pub dismiss: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<OverlayVariant>,
    /// The region it covers.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// What an [`Overlay`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OverlayEvent {
    /// The cancel key was pressed.
    Dismiss,
}

/// An overlay: the scrim fades in over the region and takes its presses; the spinner turns until it lifts.
#[component]
pub fn Overlay(props: OverlayProps, cx: Scope<OverlayEvent>) -> impl IntoElement {
    let hatch = move || props.variant.get() == OverlayVariant::Hatch;
    let card = signal(px(0.0));
    view().relative().min_h(move || if props.open.get() { card.get() + space::S4 * 2.0 } else { space::S0 }).child(props.children).child(when(
        move || props.open.get(),
        move || {
            view()
                .absolute()
                .inset(space::S0)
                .items_center()
                .justify_center()
                .p(space::S4)
                // Swallows presses so they do not reach the region it covers; neither a Tab stop nor an element screen readers meet.
                .focusable(false)
                .accessible(false)
                .on_press(|| {})
                .child(view().absolute().inset(space::S0).bg(color::background).opacity(0.85).style_when(hatch, |s| s.hidden()))
                .child(hatched().style_when(move || !hatch(), |s| s.hidden()))
                .child(
                    view()
                        .on_layout(move |frame: &Bounds<Points>| card.set(frame.size.height))
                        .accessible(true)
                        .role(AccessibilityRole::Alert)
                        .label(props.message)
                        .items_center()
                        .gap(space::S2)
                        .p(space::S4)
                        .max_w(space::S9 * 6.0)
                        .rounded(radius::STANDARD)
                        .border(stroke::BORDER)
                        .border_color(color::foreground)
                        .bg(color::card)
                        .child(spinner().label(props.message).variant(SpinnerVariant::default()).size(Size::Default))
                        .child(typeset(text(props.message), text::LABEL).uppercase().text_center().text_color(color::foreground))
                        .child(typeset(text(props.detail), text::BODY).text_center().text_color(color::muted_foreground))
                        .child(view().style_when(move || props.dismiss.with(|d| d.is_empty()), |s| s.hidden()).child(button().label(props.dismiss).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(OverlayEvent::Dismiss)))),
                )
        },
    ))
}
