//! 0044 TriStateCheckbox: an "all" box over its children, showing a check, a dash for a partial set, or nothing (reference image 2 TRISTATECHECKBOX).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        checkbox::{check_box, option_label},
        icon::{IconGlyph, icon},
        radio_group::ring,
    },
    tokens::{color, motion, size, space, stroke, text},
};

/// The props of [`TriStateCheckbox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TriStateCheckboxProps {
    /// The parent box's label, shown upper case.
    pub label: Prop<SharedString>,
    /// The children's labels, in order.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The checked children's labels; the set keeps what was pressed until the app sets another list.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// The tag beside the parent while only some children are checked.
    #[prop(default)]
    pub mixed: Prop<SharedString>,
    /// The box and type size.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses; drawn gray.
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
    let all = computed(move || {
        let n = chosen.with(Vec::len);
        n > 0 && n == props.items.with(Vec::len)
    });
    let some = computed(move || !all.get() && chosen.with(|c| !c.is_empty()));
    let report = move |picked: Vec<SharedString>| {
        chosen.set(picked.clone());
        cx.emit(TriStateCheckboxEvent::Change(picked.iter().map(ToString::to_string).collect()));
    };
    let (pop, dash, tag) = (animated_value(0.0), animated_value(0.0), animated_value(0.0));
    effect(move || animate(&pop, if all.get() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
    effect(move || animate(&dash, if some.get() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
    effect(move || animate(&tag, if some.get() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let micro = text::MICRO;
    let child = move |name: ReadSignal<SharedString>, _index: ReadSignal<usize>| {
        let on = move || chosen.with(|c| c.contains(&name.get()));
        let mark = animated_value(0.0);
        effect(move || animate(&mark, if on() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
        state_transition(
            nsh_base::checkbox()
                .checked(move || on())
                .disabled(disabled)
                .accessibility_label(move || Some(name.get()))
                .on_change(move |next: &bool| {
                    let tag = name.get_untracked();
                    report(props.items.with_untracked(|items| items.iter().filter(|i| if **i == tag { *next } else { chosen.with_untracked(|c| c.contains(i)) }).cloned().collect()));
                })
                .group()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .min_h(move || touch_height(size::CONTROL_SMALL))
                .child(view().w(space::S3).h(stroke::HAIRLINE).bg(color::border))
                .child(check_box(view(), size, on, move || false, disabled).child(view().bind_transform(TransformKind::Scale, &mark).child(icon().glyph(IconGlyph::Check).size(Size::Small))))
                .child(option_label(text(name), size, disabled)),
        )
    };
    view()
        .gap(space::S1)
        .child(state_transition(
            nsh_base::checkbox()
                .checked(move || all.get())
                .indeterminate(move || some.get())
                .disabled(disabled)
                .accessibility_label(move || Some(props.label.get()))
                .on_change(move |next: &bool| report(if *next { props.items.get_untracked() } else { Vec::new() }))
                .group()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .min_h(move || touch_height(size::CONTROL))
                .child(
                    check_box(view(), size, move || all.get(), move || false, disabled)
                        .child(view().absolute().bind_transform(TransformKind::Scale, &pop).child(icon().glyph(IconGlyph::Check).size(Size::Small)))
                        .child(
                            view()
                                .w(move || ring(size.get()).0 / 2.0)
                                .h(stroke::BORDER)
                                .bg(move || if disabled.get() { color::disabled() } else { color::foreground() })
                                .bind_transform(TransformKind::ScaleX, &dash),
                        ),
                )
                .child(option_label(text(props.label), size, disabled))
                .child(
                    text(props.mixed)
                        .px(space::S1)
                        .border(stroke::HAIRLINE)
                        .border_color(color::accent)
                        .font_family(micro.font)
                        .font_weight(FontWeight(micro.weight))
                        .text_size(micro.size)
                        .line_height(micro.line_height)
                        .uppercase()
                        .text_color(color::foreground)
                        .bind_opacity(&tag),
                ),
        ))
        .child(
            view()
                .ml(move || ring(size.get()).0 / 2.0)
                .border_l(stroke::HAIRLINE)
                .border_color(color::border)
                .child(each(props.items, SharedString::clone, child)),
        )
}
