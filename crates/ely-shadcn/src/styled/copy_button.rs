//! 0008 CopyButton: a square button that puts a value on the clipboard, its glyph turning into a check for a moment.

use std::time::Duration;

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    motion::spring,
    styled::{
        button::{ButtonVariant, face, height},
        icon::{IconGlyph, icon},
    },
    tokens::motion,
};

/// The look of a [`CopyButton`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CopyButtonVariant {
    /// A border over the page.
    #[default]
    Outline,
    /// No fill until a pointer is on it, for beside the value it copies.
    Ghost,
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
    /// The side: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`CopyButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CopyButtonEvent {
    /// The value went on the clipboard, and is still the one shown.
    Copy,
}

/// How small a glyph is as it comes and goes.
const AWAY: f32 = 0.5;

/// Copies `value` when pressed; a check springs in over the glyph for `motion::HOLD`.
#[component]
pub fn CopyButton(props: CopyButtonProps, cx: Scope<CopyButtonEvent>) -> impl IntoElement {
    let copied = signal(false);
    let copies = signal(0_u32);
    let done = animated_value(0.0);
    effect(move || spring(&done, if copied.get() { 1.0 } else { 0.0 }, motion::SNAP));
    // The check is for the value copied: another one has not been.
    effect(move || {
        props.value.with(|_| ());
        copied.set(false);
    });
    let side = move || height(props.size.get());
    let mark = |glyph: IconGlyph, shown: AnimatedNode| {
        view()
            .absolute()
            .bind_opacity(&shown)
            .bind_transform(TransformKind::Scale, &shown.interpolate(&[0.0, 1.0], &[AWAY, 1.0]))
            .child(icon().glyph(glyph).size(Size::Small))
    };
    let button = nsh_base::button()
        .accessibility_label(move || Some(props.label.get()))
        .hit_slop(move || touch_slop(nsh_core::Size::new(side(), side())))
        .on_press(move || {
            let value = props.value.get_untracked();
            let written = set_clipboard_text(value.to_string());
            spawn(async move {
                if written.await == ClipboardWrite::Failed {
                    log::warn!(target: "ely::copy", "the system clipboard refused the value");
                    return;
                }
                if props.value.get_untracked() != value {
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
        .items_center()
        .justify_center()
        .size(side);
    face(button, move || match props.variant.get() {
        CopyButtonVariant::Outline => ButtonVariant::Outline,
        CopyButtonVariant::Ghost => ButtonVariant::Ghost,
    })
    .child(mark(IconGlyph::Copy, done.interpolate(&[0.0, 1.0], &[1.0, 0.0])))
    .child(mark(IconGlyph::Check, *done.node()))
}
