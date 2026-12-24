//! 0014 TextArea: several lines of text in a field box, help or an error under it and a character count across from that.

use nsh_core::{AccessibilityState, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        look::says,
        text::typeset,
        text_field::{caption, field_box, hint_line, shake},
    },
    tokens::{color, size, space, stroke, text},
};

/// The height of a [`TextArea`]; `fixed` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TextAreaVariant {
    /// Four lines tall, scrolling past them.
    #[default]
    Fixed,
    /// Alias 0026 AutoGrowInput: one line tall, growing with the text to eight lines, then scrolling.
    Grow,
}

/// The props of [`TextArea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextAreaProps {
    /// The label above the box; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The text; the box keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Shown while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The line under the box: help, or the error while `invalid`.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// At most this many characters, counted under the box, the count darker and heavier near the limit; 0 sets no limit and shows no count.
    #[prop(default)]
    pub max: Prop<u32>,
    /// The height.
    #[prop(default)]
    pub variant: Prop<TextAreaVariant>,
    /// No editing.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The text is wrong: the box and hint take the error color and the box shakes once as it turns on.
    #[prop(default)]
    pub invalid: Prop<bool>,
}

/// What a [`TextArea`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TextAreaEvent {
    /// The text changed: the new text.
    Change(String),
}

/// Lines of a fixed box.
const ROWS: f32 = 4.0;
/// Lines a growing box stops at.
const MAX_ROWS: f32 = 8.0;
/// The share of `max` from which the count stands out.
const NEAR: f32 = 0.9;

/// The room above and below the text, which makes a box of one line as tall as a text field.
fn pad() -> Points {
    (touch_height(size::CONTROL) - text::INPUT.line_height) / 2.0 - stroke::BORDER
}

/// The height of a box of `rows` lines.
fn lines(rows: f32) -> Points {
    text::INPUT.line_height * rows + (pad() + stroke::BORDER) * 2.0
}

/// A labeled field of several lines; a text that turns out wrong shakes the box once.
#[component]
pub fn TextArea(props: TextAreaProps, cx: Scope<TextAreaEvent>) -> impl IntoElement {
    let (variant, invalid, max) = (props.variant, props.invalid, props.max);
    let typed = signal(props.value.get_untracked().to_string());
    effect(move || typed.set(props.value.get().to_string()));
    let count = computed(move || typed.with(|t| t.chars().count()) as u32);
    let offset = animated_value(0.0);
    effect(move || {
        if invalid.get() {
            shake(&offset);
        }
    });
    let field = move || {
        nsh_base::input()
            .multiline(true)
            .value(typed)
            .placeholder(move || props.placeholder.get().to_string())
            .label(props.label)
            .disabled(props.disabled)
            .accessibility_state(move || AccessibilityState { invalid: invalid.get(), ..AccessibilityState::default() })
            .on_change(move |text: &str| {
                typed.set(text.to_string());
                cx.emit(TextAreaEvent::Change(text.to_string()));
            })
            .flex_1()
            .self_stretch()
            .min_w(space::S0)
            .px(space::S3)
            .py(pad())
            .font_family(text::INPUT.font)
            .font_weight(FontWeight(text::INPUT.weight))
            .text_size(text::INPUT.size)
            .line_height(text::INPUT.line_height)
            .text_color(color::foreground)
            .placeholder_color(move || nsh_core::prelude::color(color::muted_foreground()))
            .caret_color(move || nsh_core::prelude::color(color::foreground()))
    };
    // With no limit the input gets no max_length: the web reflects it into a 32-bit `maxlength`, which u32::MAX overflows.
    let limited = computed(move || max.get() > 0);
    let frame = field_box(view(), Prop::from(Size::Default), invalid, props.disabled)
        .items_start()
        .gap(space::S0)
        .px(|| space::S0)
        .h(move || if variant.get() == TextAreaVariant::Fixed { Length::from(lines(ROWS)) } else { Length::Auto })
        .min_h(lines(1.0))
        .max_h(lines(MAX_ROWS))
        .bind_transform(TransformKind::TranslateX, &offset)
        .child(when(limited, move || field().max_length(max)).otherwise(field))
        .child(dynamic(move || {
            invalid.get().then(|| view().h(text::INPUT.line_height).mt(pad()).mr(space::S3).justify_center().child(icon().glyph(IconGlyph::Alert).variant(IconVariant::Destructive).size(Size::Small)))
        }));
    let near = move || count.get() as f32 >= max.get() as f32 * NEAR;
    let readout = move || {
        typeset(text(move || format!("{} / {}", count.get(), max.get())), text::BODY)
            .tabular_nums()
            .text_color(move || if near() { color::foreground() } else { color::muted_foreground() })
            .style_when(near, |s| s.font_weight(FontWeight(text::LABEL.weight)))
    };
    view().gap(space::S2).child(caption(text(props.label).number_of_lines(1))).child(frame).child(dynamic(move || {
        let hinted = props.hint.with(|h| says(h));
        (hinted || limited.get()).then(|| {
            view()
                .flex_row()
                .justify_between()
                .gap(space::S4)
                .child(view().flex_1().child(hinted.then(|| hint_line(text(props.hint), invalid))))
                .child(limited.get().then(readout))
        })
    }))
}
