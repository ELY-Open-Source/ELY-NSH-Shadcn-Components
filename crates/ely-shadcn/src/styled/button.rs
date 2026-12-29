//! 0001 Button: a press target in shadcn's six looks and three heights, with an icon before its label.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::{touch_min, live_slop},
    motion::control_transition,
    styled::{
        icon::{IconGlyph, icon},
        look::{dimmed, raised, ringed},
        text::typeset,
    },
    tokens::{color, opacity, radius, shadow, size, space, stroke, text},
};

/// The look of a [`Button`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ButtonVariant {
    /// Filled in the primary color: the main action.
    #[default]
    Default,
    /// Filled in the destructive color: deletes or cannot be undone.
    Destructive,
    /// A border over the page.
    Outline,
    /// A quiet fill.
    Secondary,
    /// No fill until a pointer is on it.
    Ghost,
    /// Alias 0006 LinkButton: text, underlined under a pointer.
    Link,
}

/// The props of [`Button`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonProps {
    /// The label; one line, cut short where there is no room.
    pub label: Prop<SharedString>,
    /// An icon before the label.
    pub icon: Prop<Option<IconGlyph>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// The height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses.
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
    let clear = AdaptiveColor::TRANSPARENT;
    match variant {
        ButtonVariant::Default => (color::primary(), clear, color::primary_foreground()),
        ButtonVariant::Destructive => (color::destructive_fill(), clear, color::destructive_foreground()),
        ButtonVariant::Outline => (raised(), color::input(), color::foreground()),
        ButtonVariant::Secondary => (color::secondary(), clear, color::secondary_foreground()),
        ButtonVariant::Ghost | ButtonVariant::Link => (clear, clear, color::foreground()),
    }
}

/// The fill of `variant` under a pointer.
fn hovered(variant: ButtonVariant) -> AdaptiveColor {
    match variant {
        ButtonVariant::Default | ButtonVariant::Destructive => colors(variant).0.opacity(opacity::HOVER),
        ButtonVariant::Secondary => color::secondary().opacity(opacity::QUIET),
        ButtonVariant::Outline => AdaptiveColor { light: color::accent().light, dark: color::input().opacity(opacity::VEIL).dark },
        ButtonVariant::Ghost => AdaptiveColor { light: color::accent().light, dark: color::accent().opacity(opacity::VEIL).dark },
        ButtonVariant::Link => AdaptiveColor::TRANSPARENT,
    }
}

/// The height of a press target: 32, 36 or 40 pt.
pub(crate) fn height(size: Size) -> Points {
    match size {
        Size::Small => size::CONTROL_SMALL,
        Size::Default => size::CONTROL,
        Size::Large => size::CONTROL_LARGE,
    }
}

/// The look of a press target in `variant`: fill, border, label type, and its hover, press, focus and disabled states.
pub(crate) fn face<E: ComponentBuilder + Styled>(element: E, variant: impl Fn() -> ButtonVariant + Copy + 'static) -> E {
    let element = typeset(element, text::LABEL)
        .rounded(radius::MD)
        .border(stroke::BORDER)
        .bg(move || colors(variant()).0)
        .border_color(move || colors(variant()).1)
        .text_color(move || colors(variant()).2)
        .style_when(move || variant() == ButtonVariant::Outline, |s| s.shadow(shadow::XS))
        .hover(|s| s.bg(move || hovered(variant())))
        .active(|s| s.bg(move || hovered(variant())))
        .focus_visible(ringed)
        .disabled_style(dimmed);
    control_transition(element)
}

/// A press target labeled in medium type.
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let button = nsh_base::button()
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.label.get()))
        .hit_slop(move || live_slop(props.disabled.get(), nsh_core::Size::new(size::TOUCH_MIN, height(size.get()))))
        .min_w(touch_min())
        .max_w(relative(1.0))
        .on_press(move || cx.emit(ButtonEvent::Press))
        .group()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(move || if size.get() == Size::Small { space::S1_5 } else { space::S2 })
        .h(move || height(size.get()))
        .px(move || match (size.get(), props.icon.get().is_some()) {
            (Size::Small, true) => space::S2_5,
            (Size::Small, false) | (Size::Default, true) => space::S3,
            (Size::Default, false) | (Size::Large, true) => space::S4,
            (Size::Large, false) => space::S6,
        });
    let underline = move || if variant.get() == ButtonVariant::Link { color::foreground() } else { AdaptiveColor::TRANSPARENT };
    face(button, move || variant.get())
        .child(dynamic(move || props.icon.get().map(|glyph| icon().glyph(glyph).size(Size::Small))))
        .child(
            text(props.label)
                .number_of_lines(1)
                .flex_shrink(1.0)
                .underline()
                .underline_offset(space::S1)
                .text_decoration_color(AdaptiveColor::TRANSPARENT)
                .group_hover(move |s| s.text_decoration_color(underline)),
        )
}
