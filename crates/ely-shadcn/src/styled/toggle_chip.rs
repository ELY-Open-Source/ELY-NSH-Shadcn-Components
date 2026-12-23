//! 0046 ToggleChip: one latching chip with a status LED that lights while on (reference image 2 KEYCAP R=2px, REC lamp).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    tokens::{color, icon, motion, radius, size, space, stroke, text},
};

/// The look of a [`ToggleChip`] while on; `accent` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ToggleChipVariant {
    /// A vermilion LED and frame (image 2 REC).
    #[default]
    Accent,
    /// An ink fill.
    Ink,
}

/// The props of [`ToggleChip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToggleChipProps {
    /// The chip's word, shown upper case.
    pub label: Prop<SharedString>,
    /// On or off; the chip keeps what was pressed until the app sets another value.
    #[prop(default)]
    pub pressed: Prop<bool>,
    /// The look while on.
    #[prop(default)]
    pub variant: Prop<ToggleChipVariant>,
    /// The chip height: 24, 16 or 32 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses; drawn gray.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`ToggleChip`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToggleChipEvent {
    /// It was pressed: the value it asks for.
    Change(bool),
}

/// The drawn chip height at `size`.
fn chip_height(size: Size) -> Points {
    match size {
        Size::Small => space::S4,
        Size::Default => space::S5,
        Size::Large => size::CONTROL,
    }
}

/// A press or Space latches it; the LED lights over `FAST` and screen readers hear it pressed.
#[component]
pub fn ToggleChip(props: ToggleChipProps, cx: Scope<ToggleChipEvent>) -> impl IntoElement {
    let (variant, size, disabled) = (props.variant, props.size, props.disabled);
    let on = signal(props.pressed.get_untracked());
    effect(move || on.set(props.pressed.get()));
    let led = animated_value(0.0);
    effect(move || animate(&led, if on.get() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
    let ink = move || on.get() && variant.get() == ToggleChipVariant::Ink && !disabled.get();
    let label = text::LABEL;
    state_transition(
        nsh_base::toggle()
            .pressed(move || on.get())
            .disabled(disabled)
            .accessibility_label(move || Some(props.label.get()))
            .on_change(move |next: &bool| {
                on.set(*next);
                cx.emit(ToggleChipEvent::Change(*next));
            })
            .flex_row()
            .items_center()
            .gap(space::S2)
            .h(move || chip_height(size.get()))
            .min_h(move || touch_height(chip_height(size.get())))
            .px(space::S2)
            .rounded(radius::KEY)
            .border(stroke::BORDER)
            .border_color(move || if disabled.get() { color::disabled() } else if on.get() && !ink() { color::accent() } else if ink() { color::primary() } else { color::input() })
            .bg(move || if ink() { color::primary() } else { color::card() })
            .text_color(move || if disabled.get() { color::disabled() } else if ink() { color::primary_foreground() } else { color::card_foreground() })
            .hover(|s| s.border_color(color::foreground))
            .focus_visible(|s| s.border_color(color::ring))
            .child(
                view()
                    .size(icon::INDICATOR * 2.0)
                    .rounded(radius::PILL)
                    .border(stroke::HAIRLINE)
                    .border_color(move || if disabled.get() { color::disabled() } else if ink() { color::primary_foreground() } else { color::foreground() })
                    .bg(color::led_off)
                    .child(view().size_full().rounded(radius::PILL).bg(move || if ink() { color::primary_foreground() } else { color::accent() }).bind_transform(TransformKind::Scale, &led)),
            )
            .child(
                text(props.label)
                    .number_of_lines(1)
                    .flex_shrink(1.0)
                    .font_family(label.font)
                    .font_weight(FontWeight(label.weight))
                    .text_size(label.size)
                    .uppercase(),
            ),
    )
}
