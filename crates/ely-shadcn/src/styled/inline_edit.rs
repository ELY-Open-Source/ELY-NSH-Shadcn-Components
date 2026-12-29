//! 0024 InlineEdit: text that turns into a field in its place when pressed.

use nsh_core::{keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::state_transition,
    styled::{
        icon::{IconGlyph, IconVariant, icon, side},
        look::{dimmed, raised, ringed},
        text::{measure, typeset},
        text_field::entry,
    },
    tokens::{TypeStyle, color, radius, size, space, stroke, text},
};

/// The type of an [`InlineEdit`]; `body` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum InlineEditVariant {
    /// Body text.
    #[default]
    Body,
    /// A heading.
    Title,
}

/// The props of [`InlineEdit`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InlineEditProps {
    /// The text; it keeps what is saved until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// What screen readers say for it: what pressing it edits.
    pub label: Prop<SharedString>,
    /// Shown while the text is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The type.
    #[prop(default)]
    pub variant: Prop<InlineEditVariant>,
    /// No editing.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What an [`InlineEdit`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InlineEditEvent {
    /// Return or leaving the field saved it: the new text.
    Commit(String),
    /// Escape left it unchanged.
    Cancel,
}

/// The type of `variant`.
fn face(variant: InlineEditVariant) -> TypeStyle {
    match variant {
        InlineEditVariant::Body => text::BODY,
        InlineEditVariant::Title => text::H3,
    }
}

/// The room beside the text, which hangs out so that the text lines up with what stands above and below it.
const PAD: Points = space::S1_5;

/// The box of both faces, so that nothing moves as the field takes the text's place.
fn frame<E: Styled>(element: E) -> E {
    element
        .flex_row()
        .items_center()
        .gap(space::S2)
        .max_w(relative(1.0))
        .h(touch_height(size::CONTROL))
        .px(PAD)
        .rounded(radius::MD)
        .border(stroke::BORDER)
}

/// Text with a pencil; a press opens a field over it with the text selected, as wide as what is typed.
#[component]
pub fn InlineEdit(props: InlineEditProps, cx: Scope<InlineEditEvent>) -> impl IntoElement {
    let variant = props.variant;
    let shown = signal(props.value.get_untracked().to_string());
    effect(move || shown.set(props.value.get().to_string()));
    let editing = signal(false);
    let draft = signal(String::new());
    // Return and Escape give the keyboard focus back to the text.
    let back = stored(false);
    let open = move || {
        draft.set(shown.get_untracked());
        editing.set(true);
    };
    let close = move |save: bool| {
        if !editing.get_untracked() {
            return;
        }
        editing.set(false);
        if save {
            let text = draft.get_untracked();
            shown.set(text.clone());
            cx.emit(InlineEditEvent::Commit(text));
        } else {
            cx.emit(InlineEditEvent::Cancel);
        }
    };
    effect(move || {
        if props.disabled.get() {
            close(false);
        }
    });
    effect(move || {
        if editing.get() {
            on_key_with("escape", KeyOptions { when: When::Always, ..KeyOptions::default() }, move |_| {
                back.replace(true);
                close(false);
            });
        }
    });
    let field = move |style: TypeStyle| {
        let field = nsh_base::input()
            .value(draft)
            .label(props.label)
            .placeholder(move || props.placeholder.get().to_string())
            .auto_focus(true)
            .select_text_on_focus(true)
            .on_change(move |text: &str| draft.set(text.to_string()))
            .on_submit(move |_: &str| {
                back.replace(true);
                close(true);
            })
            .on_blur(move || close(true));
        let room = side(Size::Small) + space::S2;
        let wide = move || {
            let words = if draft.with(String::is_empty) { props.placeholder.get().to_string() } else { draft.get() };
            (px(measure(&words, style).ceil()) + room + PAD * 2.0).max(size::CONTROL * 4.0)
        };
        frame(view()).bg(raised).style_with(ringed).w(wide).child(typeset(entry(field, Prop::from(Size::Default), Prop::from(false), Prop::from(false)), style).text_size(move || style.size))
    };
    let words = move |style: TypeStyle| {
        let empty = move || shown.with(String::is_empty);
        let me = element_ref();
        let button = nsh_base::button()
            .element_ref(&me)
            .on_layout(move |_: &Bounds<Points>| {
                if back.replace(false) {
                    me.focus();
                }
            })
            .accessibility_label(move || Some(props.label.get()))
            .disabled(props.disabled)
            .on_press(open)
            .min_w(touch_min())
            .border_color(AdaptiveColor::TRANSPARENT)
            .hover(|s| s.bg(color::accent))
            .focus_visible(ringed)
            .disabled_style(dimmed)
            .child(
                typeset(text(move || if empty() { props.placeholder.get() } else { SharedString::from(shown.get()) }).number_of_lines(1), style)
                    .flex_shrink(1.0)
                    .text_color(move || if empty() { color::muted_foreground() } else { color::foreground() }),
            )
            .child(icon().glyph(IconGlyph::Edit).variant(IconVariant::Muted).size(Size::Small));
        state_transition(frame(button))
    };
    view().self_start().max_w(relative(1.0)).mx(if is_desktop() { -(PAD + stroke::BORDER) } else { space::S0 }).child(dynamic(move || {
        let style = face(variant.get());
        if editing.get() { field(style).into_element() } else { words(style).into_element() }
    }))
}
