//! 0046 ToggleChip: a pill that stays on until it is pressed again, a check springing into its round mark.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::{touch_min, live_slop},
    motion::state_transition,
    styled::{
        checkbox::check_box,
        checkbox_group::mark,
        icon::IconGlyph,
        look::{dimmed, raised, ringed},
        text::typeset,
    },
    tokens::{TypeStyle, color, opacity, radius, shadow, size, space, stroke, text},
};

/// The look of a [`ToggleChip`] while on; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ToggleChipVariant {
    /// A border in the primary color around a faint fill of it.
    #[default]
    Default,
    /// Filled in the primary color.
    Primary,
}

/// The props of [`ToggleChip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToggleChipProps {
    /// The chip's word.
    pub label: Prop<SharedString>,
    /// On or off; the chip keeps what was pressed until the app sets another value.
    #[prop(default)]
    pub pressed: Prop<bool>,
    /// The look while on.
    #[prop(default)]
    pub variant: Prop<ToggleChipVariant>,
    /// The height: 24, 32 or 36 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`ToggleChip`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToggleChipEvent {
    /// It was pressed: the value it asks for.
    Change(bool),
}

/// The chip's height, the room beside its mark and the type of its word at `size`.
fn metrics(size: Size) -> (Points, Points, TypeStyle) {
    match size {
        Size::Small => (space::S6, space::S1, TypeStyle { weight: text::LABEL.weight, ..text::CAPTION }),
        Size::Default => (size::CONTROL_SMALL, space::S2, text::LABEL),
        Size::Large => (size::CONTROL, space::S2_5, text::LABEL),
    }
}

/// A press or Space turns it on or off; screen readers hear it pressed or not.
#[component]
pub fn ToggleChip(props: ToggleChipProps, cx: Scope<ToggleChipEvent>) -> impl IntoElement {
    let on = signal(props.pressed.get_untracked());
    effect(move || on.set(props.pressed.get()));
    let metrics = move || metrics(props.size.get());
    let filled = move || on.get() && props.variant.get() == ToggleChipVariant::Primary;
    let round = check_box(view(), Prop::bind(move || if props.size.get() == Size::Small { Size::Small } else { Size::Default }), move || on.get(), || false, Prop::from(false))
        .rounded(radius::FULL)
        .shadow_none()
        .style_when(filled, |s| s.border_color(color::primary_foreground).bg(color::primary_foreground).text_color(color::primary))
        .child(mark(IconGlyph::Check, move || on.get()));
    let chip = nsh_base::toggle()
        .pressed(move || on.get())
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.label.get()))
        .hit_slop(move || live_slop(props.disabled.get(), nsh_core::Size::new(size::TOUCH_MIN, metrics().0)))
        .min_w(touch_min())
        .on_change(move |next: &bool| {
            on.set(*next);
            cx.emit(ToggleChipEvent::Change(*next));
        })
        .flex_row()
        .items_center()
        .gap(space::S1_5)
        .h(move || metrics().0)
        .pl(move || metrics().1)
        .pr(move || metrics().1 + space::S1)
        .rounded(radius::FULL)
        .border(stroke::BORDER)
        .border_color(move || if on.get() { color::primary() } else { color::input() })
        .bg(move || {
            if filled() {
                color::primary()
            } else if on.get() {
                color::primary().opacity(opacity::CHOSEN)
            } else {
                raised()
            }
        })
        .text_color(move || if filled() { color::primary_foreground() } else { color::foreground() })
        .shadow(shadow::XS)
        .hover(|s| s.bg(move || if filled() { color::primary().opacity(opacity::HOVER) } else { color::accent() }))
        .focus_visible(ringed)
        .disabled_style(dimmed)
        .child(round)
        .child(dynamic(move || typeset(text(props.label).number_of_lines(1), metrics().2)));
    state_transition(chip)
}
