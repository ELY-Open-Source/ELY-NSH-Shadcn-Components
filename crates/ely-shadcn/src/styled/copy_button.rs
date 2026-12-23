//! 0008 CopyButton: an IconButton that puts a value on the clipboard and shows a check for the hold time.

use std::time::Duration;

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
    },
    tokens::motion,
};

/// The look of a [`CopyButton`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CopyButtonVariant {
    /// Bone fill, ink border.
    #[default]
    Outline,
    /// Muted border and glyph, beside the value it copies.
    Quiet,
}

/// The props of [`CopyButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CopyButtonProps {
    /// What it copies.
    pub value: Prop<SharedString>,
    /// What screen readers say: what it copies.
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CopyButtonVariant>,
    /// The side: 32, 40 or 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`CopyButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CopyButtonEvent {
    /// The value went on the clipboard.
    Copy,
}

/// Copies `value` when pressed; its glyph turns to a check for `motion::HOLD`, then back.
#[component]
pub fn CopyButton(props: CopyButtonProps, cx: Scope<CopyButtonEvent>) -> impl IntoElement {
    let copied = signal(false);
    let copies = signal(0_u32);
    icon_button()
        .glyph(move || if copied.get() { IconGlyph::Check } else { IconGlyph::Copy })
        .label(props.label)
        .variant(move || match props.variant.get() {
            CopyButtonVariant::Outline => IconButtonVariant::Outline,
            CopyButtonVariant::Quiet => IconButtonVariant::Quiet,
        })
        .size(props.size)
        .on_press(move || {
            let written = set_clipboard_text(props.value.get_untracked().to_string());
            spawn(async move {
                if written.await == ClipboardWrite::Failed {
                    log::warn!(target: "ely::copy", "the system clipboard refused the value");
                    return;
                }
                copied.set(true);
                cx.emit(CopyButtonEvent::Copy);
                copies.update(|n| *n += 1);
                let this = copies.get_untracked();
                set_timeout(Duration::from_millis(motion::HOLD as u64), move || {
                    if copies.get_untracked() == this {
                        copied.set(false);
                    }
                });
            });
        })
}
