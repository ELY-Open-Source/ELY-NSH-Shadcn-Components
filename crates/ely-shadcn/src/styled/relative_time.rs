//! 0071 RelativeTime: how long ago a moment was, kept current each second, with a status LED that blinks on each change of the words and twelve cells filling toward the next one (reference image 2 status LEDs, image 6 timestamps).

use std::time::Duration;

use nsh_core::{prelude::*, time::unix_ms};

use crate::{
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, icon, motion, radius, space, stroke, text},
};

/// The look of a [`RelativeTime`]; `inline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum RelativeTimeVariant {
    /// The label and the age on one line.
    #[default]
    Inline,
    /// The label above, the age larger beside a blinking LED.
    Stamp,
}

/// The props of [`RelativeTime`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RelativeTimeProps {
    /// The moment, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub time: Prop<f64>,
    /// The caption before it; empty shows none.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Five templates: under a minute, then seconds, minutes, hours and days with `{n}`.
    #[prop(default)]
    pub units: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<RelativeTimeVariant>,
}

/// The template index and number for an age of `ms` milliseconds.
fn age(ms: f64) -> (usize, u64) {
    let s = (ms.max(0.0) / 1000.0) as u64;
    match s {
        0..10 => (0, 0),
        10..60 => (1, s),
        60..3600 => (2, s / 60),
        3600..86400 => (3, s / 3600),
        _ => (4, s / 86400),
    }
}

/// Cells across the fill bar, one per clock hour.
const CELLS: usize = 12;

/// How far an age of `ms` milliseconds has run through its unit, 0 to 1; days stay full.
fn progress(ms: f64) -> f64 {
    let s = ms.max(0.0) / 1000.0;
    match s {
        s if s < 60.0 => s / 60.0,
        s if s < 3600.0 => (s % 60.0) / 60.0,
        s if s < 86400.0 => (s % 3600.0) / 3600.0,
        _ => 1.0,
    }
}

/// The age, ticking every second; screen readers hear the label and the age.
#[component]
pub fn RelativeTime(props: RelativeTimeProps) -> impl IntoElement {
    let now = signal(unix_ms());
    set_interval(Duration::from_millis(motion::TICK as u64), move || now.set(unix_ms()));
    let words = computed(move || {
        let (i, n) = age(now.get() - props.time.get());
        props.units.with(|u| u.get(i).map(|t| t.replace("{n}", &n.to_string())).unwrap_or_default())
    });
    let blink = animated_value(0.0);
    effect(move || {
        words.with(|_| ());
        blink.set(1.0);
        animate(&blink, 0.0, motion::EMPHASIS, motion::OUT);
    });
    let stamp = move || props.variant.get() == RelativeTimeVariant::Stamp;
    let led = move || view().size(icon::INDICATOR * 2.0).rounded(radius::PILL).bg(color::led_off).child(view().size_full().rounded(radius::PILL).bg(color::accent).bind_opacity(&blink));
    let reading = move |face| view().flex_row().items_center().gap(space::S2).child(led()).child(typeset(text(move || SharedString::from(words.get())), face).text_color(color::foreground));
    let caption = move || typeset(text(props.label), text::LABEL).text_color(color::muted_foreground);
    let fill = computed(move || (progress(now.get() - props.time.get()) * CELLS as f64).ceil() as usize);
    let cells = view().flex_row().gap(stroke::HAIRLINE).children(
        (0..CELLS)
            .map(|i| state_transition(view()).w(space::S1).h(space::S1 / 2.0).bg(move || if i < fill.get() { color::foreground() } else { color::led_off() }))
            .collect::<Vec<_>>(),
    );
    view()
        .accessible(true)
        .label(move || SharedString::from(format!("{} {}", props.label.get(), words.get()).trim().to_string()))
        .gap(space::S1)
        .child(dynamic(move || {
            if stamp() {
                view().gap(space::S1).child(caption()).child(reading(text::TITLE)).into_element()
            } else {
                view().flex_row().items_center().gap(space::S2).child(caption()).child(reading(text::LABEL)).into_element()
            }
        }))
        .child(cells)
}
