//! 0061 Label: the name of a field, its unit after it and a tag while the field is required.

use nsh_core::prelude::*;

use crate::{
    motion::animate,
    styled::{look::dimmed, text::typeset},
    tokens::{color, motion, space, text},
};

/// The props of [`Label`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LabelProps {
    /// The field's name.
    pub text: Prop<SharedString>,
    /// Its unit, after the name in muted type; empty shows none.
    #[prop(default)]
    pub note: Prop<SharedString>,
    /// The tag of a required field, read with the name; empty means the field may be left out.
    #[prop(default)]
    pub required: Prop<SharedString>,
    /// The field takes no input: the label fades to half.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// A label that wraps to its width; the tag fades in when the field becomes required.
#[component]
pub fn Label(props: LabelProps) -> impl IntoElement {
    let needed = move || !props.required.with(|r| r.is_empty());
    let tag = animated_value(if untracked(needed) { 1.0 } else { 0.0 });
    effect(move || animate(&tag, if needed() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let said = move || {
        let parts = [props.text.get(), props.note.get(), props.required.get()];
        SharedString::from(parts.iter().filter(|s| !s.is_empty()).map(|s| s.as_ref()).collect::<Vec<&str>>().join(" "))
    };
    view()
        .flex_row()
        .items_baseline()
        .gap(space::S2)
        .flex_shrink(1.0)
        .min_h(auto())
        .style_when(move || props.disabled.get(), dimmed)
        .accessible(true)
        .label(said)
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_baseline()
                .gap(space::S1)
                .flex_shrink(1.0)
                .child(typeset(text(props.text), text::LABEL).flex_shrink(1.0).min_w(auto()).text_color(color::foreground))
                .child(dynamic(move || (!props.note.with(|n| n.is_empty())).then(|| typeset(text(props.note), text::BODY).flex_shrink(1.0).min_w(auto()).text_color(color::muted_foreground)))),
        )
        .child(dynamic(move || needed().then(|| typeset(text(props.required).number_of_lines(1), text::CAPTION).flex_shrink(0.0).max_w(relative(0.5)).text_color(color::muted_foreground).bind_opacity(&tag))))
}
