//! 0061 Label: an upper-case field label with a muted unit and a vermilion required mark (reference image 3 field labels, CUTOFF (HZ)).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    motion::animate,
    styled::text::typeset,
    tokens::{color, icon, motion, space, text},
};

/// The props of [`Label`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LabelProps {
    /// The words, shown upper case.
    pub text: Prop<SharedString>,
    /// A unit after it in muted ink; empty shows none.
    #[prop(default)]
    pub note: Prop<SharedString>,
    /// The required tag, read with the label; empty marks the field optional.
    #[prop(default)]
    pub required: Prop<SharedString>,
    /// Drawn gray.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// A label; the required mark scales in over `BASE` when the tag is set.
#[component]
pub fn Label(props: LabelProps) -> impl IntoElement {
    let disabled = props.disabled;
    let needed = move || !props.required.with(|r| r.is_empty());
    let mark = animated_value(if needed() { 1.0 } else { 0.0 });
    effect(move || animate(&mark, if needed() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let ink = move || if disabled.get() { color::disabled() } else { color::foreground() };
    let flag = move || if disabled.get() { color::disabled() } else { color::accent() };
    let label = text::LABEL;
    view()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .flex_shrink(1.0)
        .min_h(auto())
        .accessible(true)
        .label(move || {
            SharedString::from([props.text.get(), props.note.get(), props.required.get()].iter().filter(|s| !s.is_empty()).map(|s| s.as_ref()).collect::<Vec<&str>>().join(" "))
        })
        .child(typeset(text(props.text).number_of_lines(1), label).flex_shrink(0.0).max_w(relative(1.0)).text_color(ink))
        .child(dynamic(move || (!props.note.with(|n| n.is_empty())).then(|| typeset(text(props.note), label).flex_shrink(1.0).text_color(color::muted_foreground))))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S1)
                .bind_opacity(&mark)
                .child(view().size(icon::INDICATOR).bg(flag).bind_transform(TransformKind::Scale, &mark))
                .child(typeset(text(props.required), text::MICRO).uppercase().text_color(flag)),
        )
}
