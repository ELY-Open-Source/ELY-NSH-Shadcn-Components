//! 0002 IconButton: a square press target holding one glyph, in Button's looks (reference image 2).

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_slop,
    styled::{
        button::{ButtonVariant, face, height},
        icon::{IconGlyph, icon},
    },
    tokens::radius,
};

/// The look of an [`IconButton`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum IconButtonVariant {
    /// Bone fill, ink border.
    #[default]
    Outline,
    /// Ink fill.
    Primary,
    /// Accent fill.
    Accent,
    /// Muted border and glyph.
    Quiet,
    /// Alias 0007 FloatingActionButton: a round accent button one size up, for the screen's main action.
    Floating,
    /// Alias 0012 CloseButton: the close glyph, muted, whatever `glyph` says.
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
    /// The side: 32, 40 or 48 pt (one step up when floating).
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses; drawn gray with a dashed border.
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
        IconButtonVariant::Primary => ButtonVariant::Primary,
        IconButtonVariant::Accent | IconButtonVariant::Floating => ButtonVariant::Accent,
        IconButtonVariant::Quiet | IconButtonVariant::Close => ButtonVariant::Quiet,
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
    let side = move || side(variant.get(), props.size.get());
    let button = nsh_base::button()
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.label.get()))
        .hit_slop(move || touch_slop(nsh_core::Size::new(side(), side())))
        .on_press(move || cx.emit(IconButtonEvent::Press))
        .items_center()
        .justify_center()
        .size(side);
    face(button, move || look(variant.get()))
        .rounded(move || if variant.get() == IconButtonVariant::Floating { radius::PILL } else { radius::MICRO })
        .child(
            icon()
                .glyph(move || if variant.get() == IconButtonVariant::Close { IconGlyph::Close } else { props.glyph.get() })
                .size(move || if variant.get() == IconButtonVariant::Floating { Size::Large } else { props.size.get() }),
        )
}
