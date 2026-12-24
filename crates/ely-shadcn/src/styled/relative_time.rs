//! 0071 RelativeTime: how long ago a moment was, in words that keep up with the clock.

use std::time::Duration;

use nsh_core::{prelude::*, time::unix_ms};

use crate::{
    styled::{look::says, number_display::around, text::typeset},
    tokens::{color, motion, space, text},
};

/// The look of a [`RelativeTime`]; `inline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum RelativeTimeVariant {
    /// The label and the age on one line.
    #[default]
    Inline,
    /// The label over the age, for a list of details.
    Stamp,
}

/// The props of [`RelativeTime`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RelativeTimeProps {
    /// The moment, in milliseconds since the Unix epoch; one still to come reads as now, one that is not finite as a dash.
    #[prop(default)]
    pub time: Prop<f64>,
    /// What happened then, before the age; empty shows none.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The words: under ten seconds, then seconds, minutes, hours and days, `{n}` the number.
    #[prop(default)]
    pub units: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<RelativeTimeVariant>,
}

/// The index of the words for an age of `ms` milliseconds, and its number.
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

/// The age, checked every second; screen readers hear the label and the age.
#[component]
pub fn RelativeTime(props: RelativeTimeProps) -> impl IntoElement {
    let now = signal(unix_ms());
    set_interval(Duration::from_millis(motion::TICK as u64), move || now.set(unix_ms()));
    let words = computed(move || {
        if !props.time.get().is_finite() {
            return SharedString::from("–");
        }
        let (unit, n) = age(now.get() - props.time.get());
        SharedString::from(props.units.with(|u| u.get(unit).map(|t| t.replace("{n}", &n.to_string())).unwrap_or_default()))
    });
    let stamp = move || props.variant.get() == RelativeTimeVariant::Stamp;
    view()
        .accessible(true)
        .label(move || SharedString::from(format!("{} {}", props.label.get(), words.get()).trim().to_string()))
        .flex_shrink(1.0)
        .min_h(auto())
        .gap(space::S1)
        .style_when(move || !stamp(), |s| s.flex_row().flex_wrap().items_baseline())
        .child(dynamic(move || props.label.with(|l| says(l)).then(|| around(text(props.label)).flex_shrink(1.0).min_w(auto()))))
        .child(when(move || words.with(|w| says(w)), move || typeset(text(words), text::LABEL).tabular_nums().text_color(color::foreground)))
}
