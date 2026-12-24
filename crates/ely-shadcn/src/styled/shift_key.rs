//! 0316 ShiftKey: a button that wakes the second functions beside it while it is held, or until a second double press once latched.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::control_transition,
    styled::{
        badge::{BadgeVariant, badge},
        button::{ButtonVariant, button, colors, height},
        icon::{IconGlyph, icon},
        look::{named, ringed, says},
        text::typeset,
        toolbar::apart,
    },
    tokens::{color, opacity, radius, shadow, size, space, stroke, text},
};

/// The look of a [`ShiftKey`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ShiftKeyVariant {
    /// A border over the page until it is on.
    #[default]
    Default,
    /// A quiet fill until it is on.
    Secondary,
}

/// The props of [`ShiftKey`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ShiftKeyProps {
    /// The button's label, the word beside it while it is latched, then the line under the functions; an empty one shows nothing.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The labels of the second functions, which take presses only while it is on.
    #[prop(default)]
    pub secondary: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ShiftKeyVariant>,
    /// The button's height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`ShiftKey`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShiftKeyEvent {
    /// It went on or off: whether it is on.
    #[args(on)]
    Shift(bool),
    /// A second function was pressed: its index.
    #[args(index)]
    Select(u32),
}

/// How far the button sinks while it is held.
const HELD: f32 = 0.98;

/// On while it is held; a double press, or Return with the focus on it, latches it on and off again.
#[component]
pub fn ShiftKey(props: ShiftKeyProps, cx: Scope<ShiftKeyEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let (held, latched) = (signal(false), signal(false));
    let on = move || held.get() || latched.get();
    let turn = move |part: Signal<bool>, to: bool| {
        let before = on();
        part.set(to);
        if on() != before {
            cx.emit(ShiftKeyEvent::Shift(on()));
        }
    };
    // A button that goes takes its hold with it.
    effect(move || {
        if word(0).is_empty() {
            untracked(|| [held, latched].into_iter().for_each(|part| turn(part, false)));
        }
    });
    let look = move || match (on(), props.variant.get()) {
        (true, _) => ButtonVariant::Default,
        (false, ShiftKeyVariant::Default) => ButtonVariant::Outline,
        (false, ShiftKeyVariant::Secondary) => ButtonVariant::Secondary,
    };
    let tall = move || match props.size.get() {
        Size::Small => size::CONTROL_SMALL,
        Size::Default => size::CONTROL,
        Size::Large => size::CONTROL_LARGE,
    };
    let shift = move || {
        control_transition(view())
            .role(AccessibilityRole::Button)
            .label(move || word(0))
            .accessibility_state(move || AccessibilityState { selected: on(), ..AccessibilityState::default() })
            .focusable(true)
            .on_press_down(move |_: &PressEvent| turn(held, true))
            .on_press_up(move |_: &PressEvent| turn(held, false))
            .on_press(move |e: &PressEvent| {
                if e.clicks == 0 || e.clicks == 2 {
                    turn(latched, !latched.get());
                }
            })
            .flex_row()
            .items_center()
            .justify_center()
            .gap(space::S2)
            .h(move || touch_height(tall()))
            .min_w(touch_min())
            .max_w(relative(1.0))
            .flex_shrink(1.0)
            .px(space::S4)
            .rounded(radius::MD)
            .border(stroke::BORDER)
            .border_color(move || colors(look()).1)
            .bg(move || colors(look()).0)
            .text_color(move || colors(look()).2)
            .shadow(shadow::XS)
            .cursor(Cursor::Pointer)
            .hover(move |s| s.bg(move || if look() == ButtonVariant::Outline { color::accent() } else { colors(look()).0.opacity(opacity::HOVER) }))
            .active(|s| s.scale(HELD))
            .focus_visible(ringed)
            .child(icon().glyph(IconGlyph::Shift).size(Size::Small))
            .child(typeset(text(move || word(0)).number_of_lines(1), text::LABEL).flex_shrink(1.0))
    };
    let lock = view()
        .accessible(true)
        .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
        .child(dynamic(move || (latched.get() && !word(1).is_empty()).then(|| badge().label(word(1)).variant(BadgeVariant::Secondary))));
    let function = move |name: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        named(move || name.get(), move || button().label(name).variant(ButtonVariant::Outline).size(Size::Small).disabled(move || !on()).on_press(move || cx.emit(ShiftKeyEvent::Select(index.get() as u32))))
    };
    let hint = dynamic(move || (!word(2).is_empty()).then(|| typeset(text(move || word(2)), text::BODY).text_color(color::muted_foreground)));
    view()
        .gap(space::S3)
        .child(view().flex_row().flex_wrap().items_center().gap(space::S3).child(named(move || word(0), shift)).child(lock))
        .child(view().flex_row().flex_wrap().gap_x(space::S2).gap_y(apart(height(Size::Small)).max(space::S2)).style_when(move || props.secondary.with(|s| !s.iter().any(|n| says(n))), |s| s.hidden()).child(each(props.secondary, SharedString::clone, function)))
        .child(hint)
}
