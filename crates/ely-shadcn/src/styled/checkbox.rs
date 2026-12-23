//! 0041 Checkbox: a rounded box that fills and pops its check in, its label and help beside it.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_min, touch_slop},
    motion::{spring, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        look::{dimmed, raised, ringed, wrong},
        radio_group::{hint, ring},
        text_field::{hint_line, shake},
    },
    tokens::{color, motion, radius, shadow, size, space, stroke, text},
};

/// The props of [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxProps {
    /// What the box turns on.
    pub label: Prop<SharedString>,
    /// A line under the label; empty shows nothing.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// The error under the box; empty means none, any other text gives the box the error color and shakes it once.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// Checked or not; the box keeps what was pressed until the app sets another value.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The box and type size.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Checkbox`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckboxEvent {
    /// It was pressed: the value it asks for.
    Change(bool),
}

/// The look of a check box at `size` inside a `group`: filled while `on`, the error color while `invalid`, faded while `disabled`, ringed while the group has the keyboard focus.
pub(crate) fn check_box<E: Styled>(element: E, size: Prop<Size>, on: impl Fn() -> bool + Copy + 'static, invalid: impl Fn() -> bool + Copy + 'static, disabled: Prop<bool>) -> E {
    state_transition(element)
        .size(move || ring(size.get()).0)
        .flex_shrink(0.0)
        .items_center()
        .justify_center()
        .rounded(radius::CHECK)
        .border(stroke::BORDER)
        .shadow(shadow::XS)
        .border_color(move || if on() { color::primary() } else { color::input() })
        .bg(move || if on() { color::primary() } else { raised() })
        .text_color(color::primary_foreground)
        .group_focus_visible(ringed)
        .style_when(invalid, wrong)
        .style_when(move || disabled.get(), dimmed)
}

/// The label type at `size`, faded while `disabled`.
pub(crate) fn option_label<E: Styled>(element: E, size: Prop<Size>, disabled: Prop<bool>) -> E {
    element
        .font_family(move || ring(size.get()).1.font)
        .font_weight(FontWeight(text::LABEL.weight))
        .text_size(move || ring(size.get()).1.size)
        .line_height(move || ring(size.get()).1.line_height)
        .text_color(color::foreground)
        .style_when(move || disabled.get(), dimmed)
}

/// One option: Space or a press flips it; an error line under it is read after its name.
#[component]
pub fn Checkbox(props: CheckboxProps, cx: Scope<CheckboxEvent>) -> impl IntoElement {
    let (size, disabled) = (props.size, props.disabled);
    let on = signal(props.checked.get_untracked());
    effect(move || on.set(props.checked.get()));
    let invalid = computed(move || props.error.with(|e| !e.is_empty()));
    let (pop, nudge) = (animated_value(if on.get_untracked() { 1.0 } else { 0.0 }), animated_value(0.0));
    effect(move || spring(&pop, if on.get() { 1.0 } else { 0.0 }, motion::SNAP));
    effect(move || {
        if invalid.get() {
            shake(&nudge);
        }
    });
    view()
        .gap(space::S2)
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
                .hit_slop(move || touch_slop(nsh_core::Size::new(size::TOUCH_MIN, ring(size.get()).1.line_height)))
                .min_w(touch_min())
                .flex_row()
                .items_start()
                .gap(space::S2)
                .group()
                .bind_transform(TransformKind::TranslateX, &nudge)
                .indicator(
                    view().h(move || ring(size.get()).1.line_height).justify_center().child(
                        check_box(view(), size, move || on.get(), move || invalid.get(), disabled)
                            .child(view().bind_transform(TransformKind::Scale, &pop).child(icon().glyph(IconGlyph::Check).size(Size::Small))),
                    ),
                )
                .child(
                    view()
                        .flex_shrink(1.0)
                        .gap(space::S0_5)
                        .child(option_label(text(props.label), size, disabled))
                        .child(dynamic(move || props.hint.with(|h| (!h.is_empty()).then(|| hint(text(h.clone())))))),
                ),
        )
        .child(dynamic(move || invalid.get().then(|| hint_line(text(props.error), Prop::from(true)))))
}
