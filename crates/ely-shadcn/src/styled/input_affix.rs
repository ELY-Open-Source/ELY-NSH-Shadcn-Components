//! 0023 InputAffix: a field with fixed muted text before and after what is typed, all in one box.

use nsh_core::{AutoCapitalize, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    styled::{
        look::says,
        text::typeset,
        text_field::{caption, entry, entry_type, field_box, field_height, hint_line},
    },
    tokens::{color, space},
};

/// The props of [`InputAffix`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputAffixProps {
    /// The label above the box; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The text; the field keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Shown while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The fixed text before the field (`$`, `https://`); empty shows none.
    #[prop(default)]
    pub prefix: Prop<SharedString>,
    /// The fixed text after the field (`USD`, `.example.com`); empty shows none.
    #[prop(default)]
    pub suffix: Prop<SharedString>,
    /// The line under the box; empty shows none.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// The box height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No editing.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What an [`InputAffix`] reports: what is typed, without the fixed text.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InputAffixEvent {
    /// The text changed: the new text.
    Change(String),
    /// Return was pressed: the text.
    Submit(String),
}

/// A labeled field between a fixed prefix and suffix.
#[component]
pub fn InputAffix(props: InputAffixProps, cx: Scope<InputAffixEvent>) -> impl IntoElement {
    let size = props.size;
    let typed = signal(props.value.get_untracked().to_string());
    effect(move || typed.set(props.value.get().to_string()));
    let field = nsh_base::input()
        .value(typed)
        .placeholder(move || props.placeholder.get().to_string())
        .label(props.label)
        .disabled(props.disabled)
        .auto_capitalize(AutoCapitalize::None)
        .on_change(move |text: &str| {
            typed.set(text.to_string());
            cx.emit(InputAffixEvent::Change(text.to_string()));
        })
        .on_submit(move |text: &str| cx.emit(InputAffixEvent::Submit(text.to_string())));
    let affix = move |words: Prop<SharedString>| {
        dynamic(move || {
            (!words.with(|w| w.is_empty())).then(|| typeset(text(words).number_of_lines(1), entry_type(size.get())).text_color(color::muted_foreground))
        })
    };
    view()
        .gap(space::S2)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(
            field_box(view(), size, Prop::from(false), props.disabled)
                .h(move || touch_height(field_height(size.get())))
                .gap(space::S1)
                .child(affix(props.prefix))
                .child(entry(field, size, Prop::from(false)))
                .child(affix(props.suffix)),
        )
        .child(dynamic(move || props.hint.with(|h| says(h)).then(|| hint_line(text(props.hint), Prop::from(false)))))
}
