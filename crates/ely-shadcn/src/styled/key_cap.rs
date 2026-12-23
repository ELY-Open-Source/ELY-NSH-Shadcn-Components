//! 0011 KeyCap: a key to press, its glyph before its legend, standing on a thicker edge it sinks into.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_slop,
    styled::{
        button::{ButtonVariant, face, height},
        icon::{IconGlyph, icon},
    },
    tokens::{space, stroke},
};

/// The look of a [`KeyCap`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KeyCapVariant {
    /// A border over the page.
    #[default]
    Outline,
    /// Filled in the primary color: a key held down or locked on.
    Primary,
}

/// The props of [`KeyCap`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KeyCapProps {
    /// The legend.
    pub label: Prop<SharedString>,
    /// A glyph before the legend.
    pub glyph: Prop<Option<IconGlyph>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<KeyCapVariant>,
    /// The height, and the least width: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`KeyCap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KeyCapEvent {
    /// It was pressed.
    Press,
}

/// A key at least as wide as it is tall, wider for a longer legend.
#[component]
pub fn KeyCap(props: KeyCapProps, cx: Scope<KeyCapEvent>) -> impl IntoElement {
    let side = move || height(props.size.get());
    let key = nsh_base::button()
        .accessibility_label(move || Some(props.label.get()))
        .hit_slop(move || touch_slop(nsh_core::Size::new(side(), side())))
        .on_press(move || cx.emit(KeyCapEvent::Press))
        .flex_row()
        .items_center()
        .justify_center()
        .gap(space::S1_5)
        .h(side)
        .min_w(side)
        .px(move || if props.size.get() == Size::Small { space::S2 } else { space::S2_5 });
    face(key, move || match props.variant.get() {
        KeyCapVariant::Outline => ButtonVariant::Outline,
        KeyCapVariant::Primary => ButtonVariant::Default,
    })
    .border_b(stroke::LINE)
    // A closure, as `face`'s own scale is: reactive styles beat static ones, whatever their order.
    .active(|s| s.scale(|| 1.0_f32).translate_y(stroke::BORDER).shadow_none())
    .child(dynamic(move || props.glyph.get().map(|glyph| icon().glyph(glyph).size(Size::Small))))
    .child(text(props.label).number_of_lines(1))
}
