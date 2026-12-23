//! 0329 ClockDisplay: a studio wall clock in seven segments; it runs on its own each second, the colons blink, a press switches 24 and 12 hour, and AM, PM and NTP lamps sit beside it (reference image 4 readout windows, image 2 lamps).

use std::time::Duration;

use nsh_core::{keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        segment_display::{SegmentDisplayVariant, segment_display},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`ClockDisplay`]; `led` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ClockDisplayVariant {
    /// Accent segments in ink windows.
    #[default]
    Led,
    /// Ink segments on bone faces.
    Lcd,
}

/// The props of [`ClockDisplay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ClockDisplayProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The time as seconds after midnight; the clock runs on from it.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The 24 and 12 hour mode names.
    #[prop(default)]
    pub modes: Prop<Vec<SharedString>>,
    /// The mode: 0 for 24 hour, 1 for 12 hour.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// The AM, PM and sync lamp captions.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Whether a time server keeps the clock.
    #[prop(default)]
    pub connected: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ClockDisplayVariant>,
    /// The digit height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`ClockDisplay`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClockDisplayEvent {
    /// A press or the M key switched the hour mode.
    #[args(index)]
    Mode(u32),
}

/// Seconds in a day.
const DAY: u32 = 86_400;

/// A wall clock, its lamps dropping under the digits and the digits shrinking where the row is too narrow; screen readers hear the time and the mode.
#[component]
pub fn ClockDisplay(props: ClockDisplayProps, cx: Scope<ClockDisplayEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let now = signal(props.value.get_untracked() % DAY);
    effect(move || now.set(props.value.get() % DAY));
    set_interval(Duration::from_millis(motion::TICK as u64), move || now.update(|t| *t = (*t + 1) % DAY));
    let twelve = signal(props.mode.get_untracked() % 2 == 1);
    effect(move || twelve.set(props.mode.get() % 2 == 1));
    let flip = move || {
        let to = !twelve.get_untracked();
        twelve.set(to);
        cx.emit(ClockDisplayEvent::Mode(to as u32));
    };
    let focused = signal(false);
    effect(move || {
        if focused.get() {
            on_key_with("m", KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| flip());
        }
    });
    let hour = move || {
        let h = now.get() / 3600;
        if twelve.get() { (h + 11) % 12 + 1 } else { h }
    };
    let part = move |i: u32| SharedString::from(format!("{:02}", if i == 0 { hour() } else if i == 1 { now.get() / 60 % 60 } else { now.get() % 60 }));
    let pm = move || now.get() >= DAY / 2;
    let colon = animated_value(1.0);
    effect(move || {
        if reduce_motion() {
            colon.set(1.0);
            return;
        }
        colon.keyframes([Keyframe::new(1.0), Keyframe::at(0.5, 0.2), Keyframe::new(1.0)], KeyframeTiming::new(motion::TICK).easing(motion::steps(2)).infinite());
    });
    let lcd = move || props.variant.get() == ClockDisplayVariant::Lcd;
    let digits = move |i: u32| {
        segment_display()
            .label(SharedString::default())
            .value(move || part(i))
            .places(2)
            .variant(move || if lcd() { SegmentDisplayVariant::Lcd } else { SegmentDisplayVariant::Led })
            .size(props.size)
    };
    let dots = move || view().gap(space::S2).bind_opacity(&colon).child(view().size(space::S1).bg(color::foreground)).child(view().size(space::S1).bg(color::foreground));
    let on = move |i: usize| match i {
        0 => twelve.get() && !pm(),
        1 => twelve.get() && pm(),
        _ => props.connected.get(),
    };
    let lamp = move |i: usize| {
        view()
            .flex_row()
            .items_center()
            .gap(space::S1)
            .child(view().size(space::S2).rounded(radius::PILL).bg(move || if on(i) { color::signal() } else { color::led_off() }))
            .child(typeset(text(move || word(i)), text::MICRO).text_color(color::muted_foreground))
    };
    state_transition(view())
        .role(AccessibilityRole::Button)
        .focusable(true)
        .label(move || {
            let mode = props.modes.with(|m| m.get(twelve.get() as usize).cloned().unwrap_or_default());
            let half = if twelve.get() { word(if pm() { 1 } else { 0 }) } else { SharedString::default() };
            let parts = [props.label.get(), SharedString::from(format!("{}:{}:{}", part(0), part(1), part(2))), half, mode];
            SharedString::from(parts.iter().filter(|p| !p.is_empty()).map(|p| p.as_ref()).collect::<Vec<&str>>().join(" "))
        })
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press(flip)
        .flex_row()
        .flex_wrap()
        .items_center()
        .self_start()
        .max_w(relative(1.0))
        .gap(space::S2)
        .min_h(touch_height(px(0.0)))
        .p(space::S1)
        .rounded(radius::MICRO)
        .border(stroke::HAIRLINE)
        .border_color(AdaptiveColor::TRANSPARENT)
        .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
        .child(view().flex_row().flex_shrink(1.0).min_w(space::S0).items_center().gap(space::S2).child(digits(0)).child(dots()).child(digits(1)).child(dots()).child(digits(2)))
        .child(
            view()
                .gap(space::S1)
                .child(lamp(0))
                .child(lamp(1))
                .child(lamp(2)),
        )
}
