//! 0198 Overlay: a veil over one part of the page while it is busy, with what is going on and a way to stop it.

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{
        alert_dialog::Passage,
        button::{ButtonVariant, button},
        look::says,
        spinner::spinner,
        text::typeset,
    },
    tokens::{color, opacity, radius, shadow, space, stroke, text},
};

/// The look of an [`Overlay`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum OverlayVariant {
    /// The part faded into the page.
    #[default]
    Default,
    /// The part blurred, so that nothing in it can be read.
    Blur,
}

/// The props of [`Overlay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OverlayProps {
    /// The part is covered while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// What is going on.
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// The line under it; empty shows none.
    #[prop(default)]
    pub detail: Prop<SharedString>,
    /// The label of the button that stops it; empty shows no button.
    #[prop(default)]
    pub dismiss: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<OverlayVariant>,
    /// The part of the page it covers.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// What an [`Overlay`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OverlayEvent {
    /// The button was pressed.
    Dismiss,
}

/// How much of the part the veil hides.
const VEIL: f32 = opacity::QUIET;

/// While it is covered the part takes no presses, keys or screen reader; a keyboard focus in it goes to the button and comes back.
#[component]
pub fn Overlay(props: OverlayProps, cx: Scope<OverlayEvent>) -> impl IntoElement {
    let blur = move || props.variant.get() == OverlayVariant::Blur;
    let passage = Passage::new(props.open);
    let (part, stop) = (element_ref(), element_ref());
    let (inside, moved, card) = (stored(false), stored(false), signal(space::S0));
    part.on_focus_in(move || _ = inside.replace(true));
    part.on_focus_out(move || _ = inside.replace(false));
    effect(move || {
        if props.open.get() {
            if inside.get() {
                moved.replace(true);
                after_answer(move || stop.focus());
            }
        } else if moved.replace(false) {
            after_answer(move || part.focus_past(None, true));
        }
    });
    let veil = move || {
        let words = |content: Prop<SharedString>, style| typeset(text(content), style).text_center();
        view()
            .absolute()
            .inset(space::S0)
            .items_center()
            .justify_center()
            .p(space::S4)
            // Swallows presses so they do not reach the part it covers; neither a Tab stop nor an element screen readers meet.
            .focusable(false)
            .accessible(false)
            .on_press(|| {})
            .bind_opacity(&passage.shown)
            .child(
                view()
                    .absolute()
                    .inset(space::S0)
                    .bg(move || color::background().opacity(if blur() { opacity::RING } else { VEIL }))
                    .style_when(blur, |s| s.backdrop_blur(space::S2)),
            )
            .child(
                view()
                    .role(AccessibilityRole::Alert)
                    .label(props.message)
                    .on_layout(move |frame: &Bounds<Points>| card.set(frame.size.height))
                    .max_w(relative(1.0))
                    .items_center()
                    .gap(space::S3)
                    .p(space::S4)
                    .rounded(radius::LG)
                    .border(stroke::BORDER)
                    .border_color(color::border)
                    .bg(color::popover)
                    .text_color(color::popover_foreground)
                    .shadow(shadow::MD)
                    // The words say it already.
                    .child(view().accessibility_elements_hidden(true).child(spinner().label(props.message)))
                    .child(
                        view()
                            .gap(space::S0_5)
                            .child(when(move || props.message.with(|m| says(m)), move || words(props.message, text::LABEL)))
                            .child(dynamic(move || props.detail.with(|d| says(d)).then(|| words(props.detail, text::BODY).text_color(color::muted_foreground)))),
                    )
                    .child(dynamic(move || {
                        props.dismiss.with(|d| says(d)).then(|| {
                            button().element_ref(&stop).label(props.dismiss).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || {
                                if props.open.get_untracked() {
                                    cx.emit(OverlayEvent::Dismiss);
                                }
                            })
                        })
                    })),
            )
    };
    view()
        .relative()
        .min_h(move || if passage.mounted.get() { card.get() + space::S4 * 2.0 } else { space::S0 })
        .child(
            view()
                .element_ref(&part)
                .disabled(props.open)
                // The scrim takes the presses, and touches around what it covers go to its neighbors.
                .pointer_events(move || if props.open.get() { PointerEvents::None } else { PointerEvents::Auto })
                .accessibility_elements_hidden(props.open)
                .child(props.children),
        )
        .child(when(move || passage.mounted.get(), veil))
}
