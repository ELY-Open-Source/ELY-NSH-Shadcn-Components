//! 0122 FormField: a label, help and an error around any control that shows no label of its own.

use nsh_core::prelude::*;

use crate::{
    adaptive::touch_height,
    styled::{look::says, text::typeset, text_field::hint_line},
    tokens::{color, size, space, text},
};

/// The look of a [`FormField`]; `stacked` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FormFieldVariant {
    /// The label over the control.
    #[default]
    Stacked,
    /// The label in a column beside the control, or over it where there is under 448 pt.
    Inline,
}

/// The props of [`FormField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormFieldProps {
    /// The label; screen readers name the group by it.
    pub label: Prop<SharedString>,
    /// Help under the control; the error takes its place.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// What is wrong with the value; empty means nothing is.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// A quiet word after the label, such as "Optional"; empty shows none.
    #[prop(default)]
    pub marker: Prop<SharedString>,
    /// A value must be given: an asterisk after the label.
    #[prop(default)]
    pub required: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FormFieldVariant>,
    /// The control.
    pub children: Prop<Children>,
}

/// Below this width an inline label goes over the control.
const FOLD: f32 = space::S16.0 * 7.0;

/// Label, control and help 8 pt apart; an error colors the label and is read out as it comes.
#[component]
pub fn FormField(props: FormFieldProps) -> impl IntoElement {
    let failed = move || props.error.with(|e| says(e));
    let wide = signal(0.0_f32);
    let beside = move || props.variant.get() == FormFieldVariant::Inline && wide.get() >= FOLD;
    let label = view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .content_center()
        .gap_x(space::S1)
        .style_when(beside, |s| s.self_start().w(space::S16 * 2.5).min_h(touch_height(size::CONTROL)))
        .child(typeset(text(props.label), text::LABEL).flex_shrink(1.0).text_color(move || if failed() { color::destructive() } else { color::foreground() }))
        .child(dynamic(move || props.required.get().then(|| typeset(text("*"), text::LABEL).text_color(color::destructive))))
        .child(dynamic(move || props.marker.with(|m| says(m)).then(|| typeset(text(props.marker), text::BODY).flex_shrink(1.0).ml(space::S1).text_color(color::muted_foreground))));
    let help = dynamic(move || {
        if failed() {
            return Some(hint_line(text(props.error), Prop::from(true)).role(AccessibilityRole::Alert));
        }
        props.hint.with(|h| says(h)).then(|| hint_line(text(props.hint), Prop::from(false)))
    });
    view()
        .role(AccessibilityRole::Group)
        .label(move || if failed() { format!("{}, {}", props.label.get(), props.error.get()) } else { props.label.get().to_string() })
        .w_full()
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .gap(space::S2)
        .style_when(beside, |s| s.flex_row().gap(space::S4))
        .child(label)
        .child(view().gap(space::S2).style_when(beside, |s| s.flex_1().min_w(space::S0)).child(props.children).child(help))
}
