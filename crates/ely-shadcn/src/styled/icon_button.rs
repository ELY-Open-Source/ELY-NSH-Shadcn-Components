//! 0002 IconButton: a square press target holding one glyph, in Button's looks.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::live_slop,
    styled::{
        button::{ButtonVariant, face, height},
        icon::{IconGlyph, icon},
    },
    tokens::{radius, shadow},
};

/// The look of an [`IconButton`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum IconButtonVariant {
    /// A border over the page.
    #[default]
    Outline,
    /// Filled in the primary color.
    Primary,
    /// A quiet fill.
    Secondary,
    /// No fill until a pointer is on it.
    Ghost,
    /// Alias 0007 FloatingActionButton: a round primary button one size up, raised over the page.
    Floating,
    /// Alias 0012 CloseButton: the close glyph, whatever `glyph` says.
    Close,
}

/// The props of [`IconButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IconButtonProps {
    /// The glyph.
    #[prop(default)]
    pub glyph: Prop<IconGlyph>,
    /// What screen readers say: the action, since the glyph has no words.
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<IconButtonVariant>,
    /// The side: 32, 36 or 40 pt (one step up when floating).
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What an [`IconButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IconButtonEvent {
    /// It was pressed.
    Press,
}

/// The Button look of `variant`.
fn look(variant: IconButtonVariant) -> ButtonVariant {
    match variant {
        IconButtonVariant::Outline => ButtonVariant::Outline,
        IconButtonVariant::Primary | IconButtonVariant::Floating => ButtonVariant::Default,
        IconButtonVariant::Secondary => ButtonVariant::Secondary,
        IconButtonVariant::Ghost | IconButtonVariant::Close => ButtonVariant::Ghost,
    }
}

/// The side at `size`, one step up when floating.
fn side(variant: IconButtonVariant, size: Size) -> Points {
    match (variant, size) {
        (IconButtonVariant::Floating, Size::Small) => height(Size::Default),
        (IconButtonVariant::Floating, _) => height(Size::Large),
        _ => height(size),
    }
}

/// A square of Button's look around a glyph, labeled for screen readers.
#[component]
pub fn IconButton(props: IconButtonProps, cx: Scope<IconButtonEvent>) -> impl IntoElement {
    let variant = props.variant;
    let floating = move || variant.get() == IconButtonVariant::Floating;
    let side = move || side(variant.get(), props.size.get());
    let button = nsh_base::button()
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.label.get()))
        .hit_slop(move || live_slop(props.disabled.get(), nsh_core::Size::new(side(), side())))
        .on_press(move || cx.emit(IconButtonEvent::Press))
        .items_center()
        .justify_center()
        .size(side);
    face(button, move || look(variant.get()))
        .rounded(move || if floating() { radius::FULL } else { radius::MD })
        .style_when(floating, |s| s.shadow(shadow::LG))
        .child(
            icon()
                .glyph(move || if variant.get() == IconButtonVariant::Close { IconGlyph::Close } else { props.glyph.get() })
                .size(move || if floating() { Size::Default } else { Size::Small }),
        )
}
