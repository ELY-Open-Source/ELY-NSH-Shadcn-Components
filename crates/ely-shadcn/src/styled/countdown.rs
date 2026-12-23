//! 0210 Countdown: the days, hours, minutes and seconds left to a moment, each digit rolling to the next.

use std::time::Duration;

use nsh_core::{AccessibilityValue, TransformKind, prelude::*};

use crate::{
    Size,
    motion::{animate, spring},
    styled::{
        look::appear,
        text::{measure, typeset},
    },
    tokens::{TypeStyle, color, motion, space, stroke, text},
};

/// The look of a [`Countdown`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CountdownVariant {
    /// Four large numbers, the unit under each.
    #[default]
    Default,
    /// One line of numbers with their units, for a sentence or a bar.
    Inline,
}

/// The props of [`Countdown`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CountdownProps {
    /// The line above it; screen readers name it by it.
    pub label: Prop<SharedString>,
    /// The moment it counts to, in milliseconds since the Unix epoch; 0, or one no date holds, is none yet.
    #[prop(default)]
    pub target: Prop<f64>,
    /// The four unit names: days, hours, minutes, seconds.
    #[prop(default)]
    pub units: Prop<Vec<SharedString>>,
    /// Shown in place of the numbers once the moment has come.
    #[prop(default)]
    pub done: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CountdownVariant>,
    /// The numbers' size: 24, 36 or 48 pt; 14, 16 or 20 pt on one line.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Seconds in each unit, days first.
const UNITS: [i64; 4] = [86_400, 3600, 60, 1];

/// The furthest moment from the Unix epoch a date in JavaScript holds, in milliseconds.
const FURTHEST: f64 = 8.64e15;

/// The room between two columns.
const GAP: Points = space::S5;

/// The numbers' type in `variant` at `size`; each digit stands on its own, so none is drawn closer to the next.
fn numbers(variant: CountdownVariant, size: Size) -> TypeStyle {
    let style = match (variant, size) {
        (CountdownVariant::Default, Size::Small) => text::STAT,
        (CountdownVariant::Default, Size::Default) => text::STAT_LARGE,
        (CountdownVariant::Default, Size::Large) => text::DISPLAY,
        (CountdownVariant::Inline, Size::Small) => text::LABEL,
        (CountdownVariant::Inline, Size::Default) => text::TITLE,
        (CountdownVariant::Inline, Size::Large) => text::H2,
    };
    TypeStyle { tracking: 0.0, ..style }
}

/// A digit in `style` that rolls when it changes: the old one leaves downwards as the new one comes from above.
fn digit(value: impl Fn() -> char + Copy + 'static, style: TypeStyle) -> View {
    let now = signal(untracked(value));
    let before = signal(now.get_untracked());
    let (roll, fade) = (animated_value(0.0), animated_value(1.0));
    let tall = style.line_height.0;
    effect(move || {
        let next = value();
        if next == now.get_untracked() {
            return;
        }
        before.set(now.get_untracked());
        now.set(next);
        roll.set(-tall);
        spring(&roll, 0.0, motion::GENTLE);
        fade.set(0.0);
        animate(&fade, 1.0, motion::BASE, motion::OUT);
    });
    let face = move |shown: Signal<char>| typeset(text(move || shown.get().to_string()), style).tabular_nums();
    let leaving = face(before).absolute().top(space::S0).left(space::S0).accessibility_elements_hidden(true);
    view()
        .h(style.line_height)
        .overflow_hidden()
        .child(face(now).bind_transform(TransformKind::TranslateY, &roll).bind_opacity(&fade))
        .child(leaving.bind_transform(TransformKind::TranslateY, &roll.interpolate(&[-tall, 0.0], &[0.0, tall])).bind_opacity(&fade.interpolate(&[0.0, 1.0], &[1.0, 0.0])))
}

/// A countdown that stops at zero, where `done` takes the numbers' place; the seconds turn red in the last minute.
#[component]
pub fn Countdown(props: CountdownProps) -> impl IntoElement {
    let now = signal(nsh_core::time::unix_ms());
    set_interval(Duration::from_millis(motion::TICK as u64), move || now.set(nsh_core::time::unix_ms()));
    let moment = computed(move || Some(props.target.get()).filter(|t| *t != 0.0 && t.abs() <= FURTHEST));
    let left = computed(move || moment.get().map_or(0, |t| ((t - now.get()) / 1000.0).ceil().max(0.0) as i64));
    let over = computed(move || left.get() == 0 && moment.get().is_some());
    let part = move |i: usize| if i == 0 { left.get() / UNITS[0] } else { left.get() % UNITS[i - 1] / UNITS[i] };
    let unit = move |i: usize| props.units.with(|u| u.get(i).cloned().unwrap_or_default());
    let number = move |i: usize, style: TypeStyle| {
        let figures = computed(move || format!("{:02}", part(i)));
        let places = computed(move || figures.with(String::len));
        view().flex_row().text_color(move || if i == 3 && moment.get().is_some() && left.get() < UNITS[2] { color::destructive() } else { color::foreground() }).child(dynamic(move || {
            let places = places.get();
            // Counted from the right, so that a digit keeps its place as the number gets shorter.
            (0..places).map(move |at| digit(move || figures.with(|f| f.chars().rev().nth(places - 1 - at).unwrap_or('0')), style)).collect::<Vec<_>>()
        }))
    };
    let spoken = move || {
        let words = (0..UNITS.len()).map(|i| format!("{} {}", part(i), unit(i))).collect::<Vec<_>>().join(" ");
        SharedString::from(if over.get() { props.done.get().to_string() } else { words })
    };
    // The columns are all as wide as two digits and the longest unit need, so that the numbers stand evenly apart.
    let column = move |style: TypeStyle| (0..UNITS.len()).map(|i| measure(&unit(i), text::CAPTION)).fold(measure("00", style), f32::max).ceil();
    let places = computed(move || format!("{:02}", part(0)).len());
    let row = move |size: Size| {
        let style = numbers(CountdownVariant::Default, size);
        column(style) * (UNITS.len() - 1) as f32 + measure(&"0".repeat(places.get()), style).ceil().max(column(style)) + GAP.0 * (UNITS.len() - 1) as f32
    };
    let room = signal(f32::INFINITY);
    // Numbers too large for the width given step down, so that the four stay in a row.
    let fitting = computed(move || {
        let sizes: &[Size] = match (props.variant.get(), props.size.get()) {
            (CountdownVariant::Inline, size) => return size,
            (_, Size::Large) => &[Size::Large, Size::Default],
            (_, Size::Default) => &[Size::Default],
            (_, Size::Small) => &[],
        };
        sizes.iter().copied().find(|size| row(*size) <= room.get() + stroke::BORDER.0).unwrap_or(Size::Small)
    });
    let body = dynamic(move || {
        let variant = props.variant.get();
        let style = numbers(variant, fitting.get());
        if over.get() {
            return appear(view()).child(typeset(text(props.done), text::TITLE).text_color(color::foreground)).into_element();
        }
        let name = move |i: usize| typeset(text(move || unit(i)).number_of_lines(1), if variant == CountdownVariant::Inline { style } else { text::CAPTION }).text_color(color::muted_foreground);
        let group = move |i: usize| match variant {
            CountdownVariant::Default => view().items_start().gap(space::S1).min_w(move || px(column(style))).child(number(i, style)).child(name(i)),
            CountdownVariant::Inline => view().flex_row().child(number(i, style)).child(name(i).font_weight(FontWeight(text::BODY.weight))),
        };
        view().flex_row().flex_wrap().gap(if variant == CountdownVariant::Inline { space::S2 } else { GAP }).children((0..UNITS.len()).map(group)).into_element()
    });
    view()
        .accessible(true)
        .role(AccessibilityRole::Timer)
        .label(props.label)
        .accessibility_value(move || Some(AccessibilityValue { text: Some(spoken().as_ref().into()), ..AccessibilityValue::default() }))
        .gap(space::S2)
        .flex_shrink(1.0)
        .min_h(auto())
        .min_w(space::S0)
        .max_w(relative(1.0))
        .on_layout(move |b: &Bounds<Points>| room.set(b.size.width.0))
        .child(typeset(text(props.label), text::BODY).text_color(color::muted_foreground))
        // Asks for the width of the size set, so that numbers stepped down grow again with the room.
        .child(view().child(when(move || props.variant.get() == CountdownVariant::Default && !over.get(), move || view().h(space::S0).w(move || px(row(props.size.get()))).max_w(relative(1.0)))).child(body))
}
