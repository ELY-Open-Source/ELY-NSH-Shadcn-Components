//! 0044 TriStateCheckbox: a box that checks every child under it, showing a dash while only some are checked.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::state_transition,
    styled::{
        checkbox::{check_box, option_label},
        checkbox_group::{mark, with_item},
        icon::IconGlyph,
        radio_group::ring,
    },
    tokens::space,
};

/// The props of [`TriStateCheckbox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TriStateCheckboxProps {
    /// The parent box's label.
    pub label: Prop<SharedString>,
    /// The children's labels, in order.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The checked children's labels; the set keeps what was pressed until the app sets another list.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// The box and type size.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`TriStateCheckbox`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TriStateCheckboxEvent {
    /// The checked children changed: their labels, in the items' order.
    Change(Vec<String>),
}

/// The parent checks or clears every child; screen readers hear it mixed while some are checked.
#[component]
pub fn TriStateCheckbox(props: TriStateCheckboxProps, cx: Scope<TriStateCheckboxEvent>) -> impl IntoElement {
    let (size, disabled) = (props.size, props.disabled);
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let checked = computed(move || props.items.with(|items| chosen.with(|c| items.iter().filter(|item| c.contains(item)).count())));
    let all = computed(move || checked.get() > 0 && checked.get() == props.items.with(Vec::len));
    let some = computed(move || checked.get() > 0 && !all.get());
    let report = move |picked: Vec<SharedString>| {
        chosen.set(picked.clone());
        cx.emit(TriStateCheckboxEvent::Change(picked.iter().map(ToString::to_string).collect()));
    };
    let row = move |input: nsh_base::CheckboxElement| {
        state_transition(input).disabled(disabled).group().flex_row().items_center().gap(space::S2).min_h(move || touch_height(ring(size.get()).1.line_height))
    };
    let child = move |name: ReadSignal<SharedString>, _: ReadSignal<usize>| {
        let on = move || chosen.with(|c| c.contains(&name.get()));
        row(nsh_base::checkbox())
            .checked(move || on())
            .accessibility_label(move || Some(name.get()))
            .on_change(move |next: &bool| report(props.items.with_untracked(|items| chosen.with_untracked(|c| with_item(items, c, &name.get_untracked(), *next)))))
            .indicator(check_box(view(), size, on, || false, disabled).child(mark(IconGlyph::Check, on)))
            .child(option_label(text(name), size, disabled))
    };
    let parent = row(nsh_base::checkbox())
        .checked(move || all.get())
        .indeterminate(move || some.get())
        .accessibility_label(move || Some(props.label.get()))
        .on_change(move |next: &bool| report(if *next { props.items.get_untracked() } else { Vec::new() }))
        .indicator(
            check_box(view(), size, move || all.get() || some.get(), || false, disabled)
                .child(mark(IconGlyph::Check, move || all.get()))
                .child(mark(IconGlyph::Minus, move || some.get())),
        )
        .child(option_label(text(props.label), size, disabled));
    let gap = if touch_min().0 > 0.0 { space::S0 } else { space::S3 };
    view().gap(gap).child(parent).child(view().gap(gap).ml(move || ring(size.get()).0 + space::S2).child(each(props.items, SharedString::clone, child)))
}
