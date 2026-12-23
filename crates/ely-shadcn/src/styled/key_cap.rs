//! 0011 KeyCap: a flat key, its legend over an optional glyph (reference image 2 0011 KEYCAP: ESC, CMD ⌘, REC ●).

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_slop,
    styled::{
        button::{ButtonVariant, face, height},
        icon::{IconGlyph, icon},
    },
    tokens::{radius, space, stroke},
};

/// The look of a [`KeyCap`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KeyCapVariant {
    /// Bone key, ink border (image 2 keycaps).
    #[default]
    Outline,
    /// Ink key: a modifier held, a key lit.
    Primary,
}

/// The props of [`KeyCap`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KeyCapProps {
    /// The legend, shown upper case.
    pub label: Prop<SharedString>,
    /// A glyph under the legend.
    pub glyph: Prop<Option<IconGlyph>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<KeyCapVariant>,
    /// The height, and the least width: 32, 40 or 48 pt; one with a glyph is one step taller.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`KeyCap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KeyCapEvent {
    /// It was pressed.
    Press,
}

/// The height of a key at `size`, one step up when it shows a glyph.
fn side(size: Size, glyph: bool) -> Points {
    match (size, glyph) {
        (Size::Small, true) => height(Size::Default),
        (_, true) => height(Size::Large),
        (size, false) => height(size),
    }
}

/// A key of 2 pt radius: the legend, then the glyph; at least square, wider for a longer legend.
#[component]
pub fn KeyCap(props: KeyCapProps, cx: Scope<KeyCapEvent>) -> impl IntoElement {
    let variant = props.variant;
    let side = move || side(props.size.get(), props.glyph.with(Option::is_some));
    let key = nsh_base::button()
        .hit_slop(move || touch_slop(nsh_core::Size::new(side(), side())))
        .on_press(move || cx.emit(KeyCapEvent::Press))
        .items_center()
        .justify_center()
        .gap(space::S1)
        .h(side)
        .min_w(side)
        .px(space::S3);
    face(key, move || match variant.get() {
        KeyCapVariant::Outline => ButtonVariant::Outline,
        KeyCapVariant::Primary => ButtonVariant::Primary,
    })
    .rounded(radius::KEY)
    .border(stroke::BORDER)
    .child(text(props.label).number_of_lines(1))
    .child(dynamic(move || props.glyph.get().map(|g| icon().glyph(g).size(Size::Small))))
}
