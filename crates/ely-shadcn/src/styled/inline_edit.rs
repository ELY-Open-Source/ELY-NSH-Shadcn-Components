//! 0024 InlineEdit: text that turns into a field in place when pressed (reference image 3 Edit Selected Token ✎).

use nsh_core::{keymap::When, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        text_field::entry,
    },
    tokens::{TypeStyle, color, motion, radius, size, space, stroke, text},
};

/// The type of an [`InlineEdit`]; `body` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum InlineEditVariant {
    /// Field type, 14 pt mono.
    #[default]
    Body,
    /// A title, 18 pt mono upper case (image 3 panel titles).
    Title,
}

/// The props of [`InlineEdit`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InlineEditProps {
    /// The text; a save reports the new one for the app to set.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// What screen readers say for it.
    pub label: Prop<SharedString>,
    /// Shown while the text is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The type.
    #[prop(default)]
    pub variant: Prop<InlineEditVariant>,
    /// No editing; the text only.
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
        InlineEditVariant::Body => text::INPUT,
        InlineEditVariant::Title => text::TITLE,
    }
}

/// `element` in capitals when `upper`.
fn case<E: Styled>(element: E, upper: bool) -> E {
    if upper { element.uppercase() } else { element }
}

/// Text with a hairline that draws under it and a muted pencil that darkens on hover; a press opens a field over it with the text selected.
#[component]
pub fn InlineEdit(props: InlineEditProps, cx: Scope<InlineEditEvent>) -> impl IntoElement {
    let variant = props.variant;
    let shown = signal(props.value.get_untracked().to_string());
    effect(move || shown.set(props.value.get().to_string()));
    let editing = signal(false);
    let draft = signal(String::new());
    let hot = signal(false);
    let line = animated_value(0.0);
    effect(move || animate(&line, if hot.get() || editing.get() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let open = move || {
        if !props.disabled.get_untracked() {
            draft.set(shown.get_untracked());
            editing.set(true);
        }
    };
    let close = move |save: bool| {
        if !editing.get_untracked() {
            return;
        }
        editing.set(false);
        hot.set(false);
        if save {
            let text = draft.get_untracked();
            shown.set(text.clone());
            cx.emit(InlineEditEvent::Commit(text));
        } else {
            cx.emit(InlineEditEvent::Cancel);
        }
    };
    effect(move || {
        if editing.get() {
            on_key_with("escape", KeyOptions { when: When::Always, ..KeyOptions::default() }, move |_| close(false));
        }
    });
    let height = move || touch_height(size::CONTROL);
    let typeface = move || face(variant.get());
    let styled = move |el: View| {
        el.font_family(typeface().font)
            .font_weight(FontWeight(typeface().weight))
            .text_size(typeface().size)
            .line_height(typeface().line_height)
    };
    view()
        .self_start()
        .min_w(space::S9)
        .child(dynamic(move || {
            let title = variant.get() == InlineEditVariant::Title;
            if editing.get() {
                let field = nsh_base::input()
                    .value(draft)
                    .label(props.label)
                    .placeholder(move || props.placeholder.get().to_string())
                    .auto_focus(true)
                    .select_text_on_focus(true)
                    .on_change(move |text: &str| draft.set(text.to_string()))
                    .on_submit(move |_: &str| close(true))
                    .on_blur(move || close(true));
                styled(
                    view()
                        .flex_row()
                        .items_center()
                        .h(height)
                        .px(space::S1)
                        .rounded(radius::KEY)
                        .bg(color::card)
                        .border(stroke::FOCUS)
                        .border_color(color::ring),
                )
                .child(case(entry(field, Prop::from(Size::Default), Prop::from(false)).text_size(move || typeface().size), title))
                .into_element()
            } else {
                styled(view().flex_row().items_center().gap(space::S2).h(height).px(space::S1))
                    .child(state_transition(
                        nsh_base::button()
                            .accessibility_label(move || Some(props.label.get()))
                            .disabled(props.disabled)
                            .on_press(open)
                            .on_mouse_enter(move |_: &MouseEvent| hot.set(true))
                            .on_mouse_leave(move |_: &MouseEvent| hot.set(false))
                            .flex_row()
                            .items_center()
                            .gap(space::S2)
                            .rounded(radius::KEY)
                            .text_color(move || if shown.with(String::is_empty) { color::muted_foreground() } else { color::foreground() })
                            .focus(|s| s.text_color(color::ring))
                            .child(
                                case(
                                    text(move || if shown.with(String::is_empty) { props.placeholder.get().to_string() } else { shown.get() })
                                        .number_of_lines(1),
                                    title,
                                ),
                            )
                            .child(icon().glyph(IconGlyph::Edit).variant(move || if hot.get() { IconVariant::Current } else { IconVariant::Muted }).size(Size::Small)),
                    ))
                    .into_element()
            }
        }))
        .child(view().h(stroke::HAIRLINE).bg(color::ring).origin_left().bind_transform(TransformKind::ScaleX, &line))
}
