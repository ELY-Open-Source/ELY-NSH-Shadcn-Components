//! 0041 Checkbox: a sharp 1 pt box that fills vermilion and pops its check in; a locked box shows a cross (reference image 2 TRISTATECHECKBOX).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        radio_group::{hint, ring},
        text_field::{hint_line, shake},
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The props of [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxProps {
    /// What the box turns on, shown upper case beside it.
    pub label: Prop<SharedString>,
    /// A line under the label; empty shows nothing.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// The error under the box; empty means none, any other text turns the box vermilion and shakes it once.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// Checked or not; the box keeps what was pressed until the app sets another value.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The box and type size.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses; a checked box shows a cross, all drawn gray.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Checkbox`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckboxEvent {
    /// It was pressed: the value it asks for.
    Change(bool),
}

/// The look of a check box at `size` inside a `group`: sharp, 1 pt stroke, vermilion fill with an ink mark while `on`, the error color while `invalid`, gray while `disabled`, the ring while the group has the keyboard focus.
pub(crate) fn check_box<E: Styled>(element: E, size: Prop<Size>, on: impl Fn() -> bool + Copy + 'static, invalid: impl Fn() -> bool + Copy + 'static, disabled: Prop<bool>) -> E {
    state_transition(element)
        .size(move || ring(size.get()).0)
        .flex_shrink(0.0)
        .items_center()
        .justify_center()
        .rounded(radius::NONE)
        .border(stroke::BORDER)
        .border_color(move || if disabled.get() { color::muted_foreground() } else if invalid() { color::destructive() } else if on() { color::primary() } else { color::foreground() })
        .bg(move || if on() && !disabled.get() { color::primary() } else { color::card() })
        .text_color(move || if disabled.get() { color::muted_foreground() } else { color::primary_foreground() })
        .group_hover(|s| s.border_color(color::foreground))
        .group_focus_visible(|s| s.border(stroke::BORDER).border_color(color::ring))
}

/// The label type at `size`, upper case, gray while `disabled`.
pub(crate) fn option_label<E: Styled>(element: E, size: Prop<Size>, disabled: Prop<bool>) -> E {
    element
        .font_family(move || ring(size.get()).1.font)
        .font_weight(FontWeight(text::LABEL.weight))
        .text_size(move || ring(size.get()).1.size)
        .line_height(move || ring(size.get()).1.line_height)
        .text_color(move || if disabled.get() { color::muted_foreground() } else { color::foreground() })
}

/// One option: Space or a press flips it; an error line under it is read after its name.
#[component]
pub fn Checkbox(props: CheckboxProps, cx: Scope<CheckboxEvent>) -> impl IntoElement {
    let (size, disabled) = (props.size, props.disabled);
    let on = signal(props.checked.get_untracked());
    effect(move || on.set(props.checked.get()));
    let invalid = computed(move || props.error.with(|e| !e.is_empty()));
    let (pop, nudge) = (animated_value(if on.get_untracked() { 1.0 } else { 0.0 }), animated_value(0.0));
    effect(move || animate(&pop, if on.get() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
    effect(move || {
        if invalid.get() {
            shake(&nudge);
        }
    });
    view()
        .gap(space::S1)
        .child(
            nsh_base::checkbox()
                .checked(move || on.get())
                .disabled(disabled)
                .invalid(move || invalid.get())
                .accessibility_label(move || Some(props.label.get()))
                .accessibility_hint(move || props.hint.with(|h| (!h.is_empty()).then(|| h.clone())))
                .on_change(move |next: &bool| {
                    on.set(*next);
                    cx.emit(CheckboxEvent::Change(*next));
                })
                .flex_row()
                .items_start()
                .gap(space::S2)
                .min_h(move || touch_height(ring(size.get()).0))
                .group()
                .bind_transform(TransformKind::TranslateX, &nudge)
                .child(
                    check_box(view(), size, move || on.get(), move || invalid.get(), disabled).child(
                        view()
                            .bind_transform(TransformKind::Scale, &pop)
                            .child(icon().glyph(move || if disabled.get() { IconGlyph::Close } else { IconGlyph::Check }).size(Size::Small)),
                    ),
                )
                .child(
                    view()
                        .flex_shrink(1.0)
                        .gap(space::S0)
                        .child(option_label(text(props.label), size, disabled))
                        .child(dynamic(move || props.hint.with(|h| (!h.is_empty()).then(|| hint(text(h.clone())))))),
                ),
        )
        .child(dynamic(move || invalid.get().then(|| hint_line(text(props.error), Prop::from(true)))))
}
