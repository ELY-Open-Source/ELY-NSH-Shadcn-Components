//! 0001 Button: `nsh_base::Button`'s behavior in the look of reference image 2.

use nsh_core::prelude::*;

use crate::{
    Size, adaptive::{touch_min, touch_slop}, motion::state_transition,
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`Button`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ButtonVariant {
    /// Bone fill, ink border (image 2 LEARN MORE).
    #[default]
    Outline,
    /// Ink fill (image 2 CONFIRM ACTION).
    Primary,
    /// Accent fill (image 2 CREATE NEW).
    Accent,
    /// Muted border and text (image 2 CANCEL).
    Quiet,
    /// Alias 0006 LinkButton: underlined text, no fill or border.
    Link,
}

/// The props of [`Button`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonProps {
    /// The label, shown upper case.
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// The height: 32, 40 or 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses; drawn gray with a dashed border (R7).
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Button`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ButtonEvent {
    /// It was pressed.
    Press,
}

/// The fill, border and text colors of `variant` at rest.
pub(crate) fn colors(variant: ButtonVariant) -> (AdaptiveColor, AdaptiveColor, AdaptiveColor) {
    match variant {
        ButtonVariant::Outline => (color::card(), color::border(), color::card_foreground()),
        ButtonVariant::Primary => (color::primary(), color::primary(), color::primary_foreground()),
        ButtonVariant::Accent => (color::accent(), color::accent(), color::accent_foreground()),
        ButtonVariant::Quiet => (color::card(), color::muted_foreground(), color::muted_foreground()),
        ButtonVariant::Link => (AdaptiveColor::TRANSPARENT, AdaptiveColor::TRANSPARENT, color::foreground()),
    }
}

/// The fill and text colors of `variant` while pressed (R6).
fn pressed(variant: ButtonVariant) -> (AdaptiveColor, AdaptiveColor) {
    match variant {
        ButtonVariant::Primary => (color::accent(), color::accent_foreground()),
        ButtonVariant::Link => (AdaptiveColor::TRANSPARENT, color::destructive()),
        _ => (color::primary(), color::primary_foreground()),
    }
}

/// The fill of `variant` under a pointer.
fn hovered(variant: ButtonVariant) -> AdaptiveColor {
    match variant {
        ButtonVariant::Outline | ButtonVariant::Quiet => color::muted(),
        _ => colors(variant).0,
    }
}

/// The height of a press target: 32, 40 or 48 pt.
pub(crate) fn height(size: Size) -> Points {
    match size {
        Size::Small => size::CONTROL,
        Size::Default => size::CONTROL_LARGE,
        Size::Large => space::S8,
    }
}

/// The look of a press target in `variant`: fill, 2 pt border, label type, and its hover, press, focus and disabled states.
pub(crate) fn face<E: ComponentBuilder + Styled>(element: E, variant: impl Fn() -> ButtonVariant + Copy + 'static) -> E {
    let label = text::LABEL;
    let element = element
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .bg(move || colors(variant()).0)
        .border_color(move || colors(variant()).1)
        .text_color(move || colors(variant()).2)
        .font_family(label.font)
        .font_weight(FontWeight(label.weight))
        .text_size(label.size)
        .line_height(label.line_height)
        .uppercase()
        .hover(|s| s.bg(move || hovered(variant())))
        .active(|s| s.bg(move || pressed(variant()).0).border_color(move || pressed(variant()).0).text_color(move || pressed(variant()).1))
        .focus(|s| s.border_color(color::ring))
        .disabled_style(|s| s.bg(color::background).border(stroke::HAIRLINE).border_dashed().border_color(color::disabled).text_color(color::disabled));
    state_transition(element)
}

/// A press target labeled in upper case mono, in four looks and three sizes.
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let variant = props.variant;
    let button = nsh_base::button()
        .disabled(props.disabled)
        .hit_slop(move || touch_slop(nsh_core::Size::new(size::TOUCH_MIN, height(props.size.get()))))
        .min_w(touch_min())
        .on_press(move || cx.emit(ButtonEvent::Press))
        .flex_row()
        .items_center()
        .justify_center()
        .h(move || height(props.size.get()));
    face(button, move || variant.get())
        .child(
            view()
                .h_full()
                .justify_center()
                .px(move || if props.size.get() == Size::Small { space::S3 } else { space::S4 })
                .child(
                    text(props.label)
                        .number_of_lines(1)
                        .underline()
                        .text_decoration_color(move || if variant.get() == ButtonVariant::Link { colors(ButtonVariant::Link).2 } else { AdaptiveColor::TRANSPARENT }),
                ),
        )
}
