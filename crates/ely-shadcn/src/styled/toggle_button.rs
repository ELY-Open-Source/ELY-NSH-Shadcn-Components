//! 0003 ToggleButton: a button that stays on until it is pressed again, shaded and outlined while on.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::{touch_min, live_slop},
    styled::{
        button::{ButtonVariant, face, height},
        icon::{IconGlyph, icon},
        text::{measure, typeset},
    },
    tokens::{color, size, space, text},
};

/// The look of a [`ToggleButton`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ToggleButtonVariant {
    /// No fill until it is on or a pointer is on it.
    #[default]
    Default,
    /// A border over the page.
    Outline,
}

/// The props of [`ToggleButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToggleButtonProps {
    /// The label.
    pub label: Prop<SharedString>,
    /// An icon before the label.
    pub icon: Prop<Option<IconGlyph>>,
    /// On or off; the app owns it and sets it from `onChange`.
    #[prop(default)]
    pub pressed: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ToggleButtonVariant>,
    /// The height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`ToggleButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToggleButtonEvent {
    /// It was pressed: the value it asks for.
    Change(bool),
}

/// A press target that stays shaded, outlined and in medium type while on, at the same width; screen readers hear it pressed or not.
#[component]
pub fn ToggleButton(props: ToggleButtonProps, cx: Scope<ToggleButtonEvent>) -> impl IntoElement {
    let (on, size) = (props.pressed, props.size);
    let toggle = nsh_base::toggle()
        .pressed(on)
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.label.get()))
        .hit_slop(move || live_slop(props.disabled.get(), nsh_core::Size::new(size::TOUCH_MIN, height(size.get()))))
        .min_w(move || touch_min().max(height(size.get())))
        .max_w(relative(1.0))
        .on_change(move |next: &bool| cx.emit(ToggleButtonEvent::Change(*next)))
        .flex_row()
        .items_center()
        .justify_center()
        .gap(space::S2)
        .h(move || height(size.get()))
        .px(move || match size.get() {
            Size::Small => space::S1_5,
            Size::Default => space::S2,
            Size::Large => space::S2_5,
        });
    face(toggle, move || match props.variant.get() {
        ToggleButtonVariant::Default => ButtonVariant::Ghost,
        ToggleButtonVariant::Outline => ButtonVariant::Outline,
    })
    .style_when(move || on.get(), |s| s.bg(color::accent).border_color(color::primary).text_color(color::accent_foreground))
    .child(dynamic(move || props.icon.get().map(|glyph| icon().glyph(glyph).size(Size::Small))))
    .child(
        typeset(text(props.label).number_of_lines(1), text::BODY)
            .w(move || px(props.label.with(|l| measure(l, text::LABEL)).ceil()))
            .flex_shrink(1.0)
            .text_center()
            .style_when(move || on.get(), |s| s.font_weight(FontWeight(text::LABEL.weight))),
    )
}
