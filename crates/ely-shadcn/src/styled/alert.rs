//! 0081 Alert: a banner whose severity rail grows down as it mounts, its glyph, title and line, an action key and a dismiss key; danger is an ink banner with a vermilion frame (reference image 7 0455 KILLSWITCHPANEL, image 2 status rows).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        button::{ButtonVariant, button},
        icon::{IconGlyph, icon},
        icon_button::{IconButtonVariant, icon_button},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The severity of an [`Alert`]; `info` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AlertVariant {
    /// Ink rail, an arrow: something changed.
    #[default]
    Info,
    /// Signal-green rail, a check: something finished.
    Success,
    /// Vermilion rail, an alert mark: look soon.
    Warning,
    /// Ink banner, vermilion frame and rail: act now (image 7 KILLSWITCHPANEL).
    Danger,
}

/// The props of [`Alert`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertProps {
    /// The title, shown upper case.
    pub title: Prop<SharedString>,
    /// The line under it.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The action key's legend; empty shows no key.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// What screen readers call the dismiss key; empty shows no key.
    #[prop(default)]
    pub dismiss: Prop<SharedString>,
    /// The severity.
    #[prop(default)]
    pub variant: Prop<AlertVariant>,
}

/// What an [`Alert`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlertEvent {
    /// The action key was pressed.
    Action,
    /// The dismiss key was pressed.
    Dismiss,
}

/// A banner screen readers hear as an alert; the rail grows over `EMPHASIS` when it mounts.
#[component]
pub fn Alert(props: AlertProps, cx: Scope<AlertEvent>) -> impl IntoElement {
    let variant = props.variant;
    let grow = animated_value(0.0);
    animate(&grow, 1.0, motion::EMPHASIS, motion::OUT);
    let danger = move || variant.get() == AlertVariant::Danger;
    let tone = move || match variant.get() {
        AlertVariant::Info => color::foreground(),
        AlertVariant::Success => color::signal(),
        AlertVariant::Warning | AlertVariant::Danger => color::accent(),
    };
    let ink = move || if danger() { color::inverse_foreground() } else { color::foreground() };
    let glyph = move || match variant.get() {
        AlertVariant::Info => IconGlyph::ArrowRight,
        AlertVariant::Success => IconGlyph::Check,
        AlertVariant::Warning | AlertVariant::Danger => IconGlyph::Alert,
    };
    view()
        .role(AccessibilityRole::Alert)
        .flex_row()
        .rounded(radius::MICRO)
        .border(move || if danger() { stroke::BORDER } else { stroke::HAIRLINE })
        .border_color(move || if danger() { color::accent() } else { color::border() })
        .bg(move || if danger() { color::inverse() } else { color::card() })
        .overflow_hidden()
        .child(view().w(stroke::BORDER * 2.0).bg(tone).origin_top().bind_transform(TransformKind::ScaleY, &grow))
        .child(
            view()
                .flex_1()
                .min_w(space::S0)
                .flex_row()
                .flex_wrap()
                .items_start()
                .gap(space::S3)
                .p(space::S3)
                .child(dynamic(move || icon().glyph(glyph()).size(Size::Default).text_color(tone)))
                .child(
                    view()
                        .flex_1()
                        .min_w(space::S9 * 3.0)
                        .gap(space::S1)
                        .child(typeset(text(props.title), text::LABEL).text_color(ink))
                        .child(typeset(text(props.body), text::BODY).text_color(move || if danger() { color::inverse_foreground() } else { color::muted_foreground() })),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(space::S2)
                        .child(dynamic(move || {
                            (!props.action.with(|a| a.is_empty())).then(|| button().label(props.action).variant(if danger() { ButtonVariant::Accent } else { ButtonVariant::Outline }).size(Size::Small).on_press(move || cx.emit(AlertEvent::Action)))
                        }))
                        .child(dynamic(move || {
                            (!props.dismiss.with(|d| d.is_empty())).then(|| icon_button().glyph(IconGlyph::Close).label(props.dismiss).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(AlertEvent::Dismiss)))
                        })),
                ),
        )
}
