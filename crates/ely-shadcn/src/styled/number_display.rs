//! 0070 NumberDisplay: a figure under its label whose digits roll to each new value; a change shows an arrow and its sign.

use std::cmp::Ordering;

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::{animate, spring},
    styled::{
        icon::{IconGlyph, icon},
        look::says,
        text::{resized, typeset},
    },
    tokens::{TypeStyle, color, motion, space, text},
};

/// The look of a [`NumberDisplay`]; `plain` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum NumberDisplayVariant {
    /// The number alone.
    #[default]
    Plain,
    /// A change: an arrow up or down and the sign before the number, green as it rises and red as it falls.
    Delta,
}

/// The props of [`NumberDisplay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NumberDisplayProps {
    /// The number; one that is not finite shows a dash.
    #[prop(default)]
    pub value: Prop<f64>,
    /// How many digits stand after the point, at most 15; the number is rounded to them.
    #[prop(default)]
    pub decimals: Prop<u32>,
    /// What the number is, above it; empty shows none.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The unit after the number; empty shows none.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<NumberDisplayVariant>,
    /// The type of the number: 18, 24 or 36 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The type of a figure at `size`.
pub(crate) fn figure(size: Size) -> TypeStyle {
    match size {
        Size::Small => text::H3,
        Size::Default => text::STAT,
        Size::Large => text::STAT_LARGE,
    }
}

/// The type of the words around a figure: what it is and its unit.
pub(crate) fn around<E: Styled>(element: E) -> E {
    typeset(element, text::BODY).text_color(color::muted_foreground)
}

/// How much sooner than what it stands beside a text narrows.
pub(crate) const YIELD: f32 = 1000.0;

/// The unit after a figure, cut short before the figure shrinks; none while `unit` is empty.
pub(crate) fn unit_after(unit: Prop<SharedString>) -> AnyElement {
    dynamic(move || unit.with(|u| says(u)).then(|| around(text(unit).number_of_lines(1)).flex_shrink(YIELD).overflow_hidden()))
}

/// How much wider than its room a figure may be before it shrinks: layout rounds to device pixels.
const ROUNDING: f32 = 0.5;

/// `figure`, scaled down to the room it has where that is less than its width; a scale leaves the layout alone, so nothing measured depends on it.
pub(crate) fn fitted(figure: View) -> View {
    let (room, need) = (signal(f32::INFINITY), signal(0.0));
    let fit = move || if need.get() > room.get() + ROUNDING { room.get() / need.get() } else { 1.0 };
    view()
        .flex_row()
        .flex_shrink(1.0)
        .max_w(relative(1.0))
        .overflow_hidden()
        .on_layout(move |frame: &Bounds<Points>| room.set(frame.size.width.0))
        .child(figure.origin_left().scale(fit).on_layout(move |frame: &Bounds<Points>| need.set(frame.size.width.0)))
}

/// A character of a number: its place, counted from the point to the left, and itself unless it is a digit.
type Cell = (i32, Option<char>);

/// The place of a sign: before the digits, however many there are.
const SIGN: i32 = i32::MAX;

/// The digits a digit rolls through; after the 9 comes the next 0.
const REEL: &str = "0\n1\n2\n3\n4\n5\n6\n7\n8\n9\n0";

/// The digits of a turn.
const TURN: f32 = 10.0;

/// The share of a line at its top and bottom in which a rolling digit fades.
const EDGE: f32 = 0.15;

/// The characters of `shown`, each at a place it keeps while the number changes, so that a digit rolls where it stands.
fn cells(shown: &str) -> Vec<Cell> {
    let after_digits = shown.chars().enumerate().filter(|(_, c)| c.is_ascii_digit()).map(|(i, _)| i + 1).last();
    let point = shown.chars().position(|c| c == '.').or(after_digits).unwrap_or(0) as i32;
    let cell = |(i, c): (usize, char)| match c {
        c if c.is_ascii_digit() => (point - i as i32, None),
        '+' | '-' if i == 0 => (SIGN, Some(c)),
        c => (point - i as i32, Some(c)),
    };
    shown.chars().enumerate().map(cell).collect()
}

/// The digit `shown` has at `place`.
fn digit(shown: &str, place: i32) -> Option<f32> {
    cells(shown).into_iter().zip(shown.chars()).find(|(cell, _)| *cell == (place, None)).and_then(|(_, c)| c.to_digit(10)).map(|d| d as f32)
}

/// How far from zero the number in `shown` is.
fn magnitude(shown: &str) -> f64 {
    shown.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect::<String>().parse().unwrap_or(0.0)
}

/// `shown` in `style`, each digit in its `tone` and `tile` rolling up as the number grows and down as it shrinks; the view around it speaks for it.
pub(crate) fn rolling(
    shown: impl Fn() -> String + Copy + 'static,
    style: impl Fn() -> TypeStyle + Copy + 'static,
    tone: impl Fn(i32) -> AdaptiveColor + Copy + 'static,
    tile: impl Fn(View) -> View + Copy + 'static,
) -> View {
    let reading = signal((untracked(shown), true));
    let changed = stored(false);
    effect(move || {
        let next = shown();
        let (before, _) = reading.get_untracked();
        if next != before {
            changed.replace(true);
            let grew = magnitude(&next) >= magnitude(&before);
            reading.set((next, grew));
        }
    });
    let line = animated_value(-untracked(style).line_height.0);
    effect(move || line.set(-style().line_height.0));
    let soft = || {
        let shown = nsh_core::prelude::color(color::foreground());
        let stop = |alpha: f32, at: f32| ColorStop::from((shown.opacity(alpha), percentage(at)));
        vec![stop(0.0, 0.0), stop(1.0, EDGE), stop(1.0, 1.0 - EDGE), stop(0.0, 1.0)]
    };
    let cell = move |cell: ReadSignal<Cell>, _: ReadSignal<usize>| {
        let (place, mark) = cell.get_untracked();
        let enters = changed.with(|c| *c);
        let seen = animated_value(if enters { 0.0 } else { 1.0 });
        if enters {
            animate(&seen, 1.0, motion::BASE, motion::OUT);
        }
        let paint = move || tone(place);
        if let Some(mark) = mark {
            let mark = if mark == '-' { '−' } else { mark };
            return resized(text(mark.to_string()), style).text_color(paint).bind_opacity(&seen).into_element();
        }
        let first = reading.with_untracked(|(shown, _)| digit(shown, place)).unwrap_or(0.0);
        // Runs on past 9 and below 0, so that the reel turns the short way round the end.
        let at = stored(first);
        let turn = animated_value(first);
        effect(move || {
            let (next, grew) = reading.with(|(shown, grew)| (digit(shown, place), *grew));
            let (Some(next), from) = (next, at.with(|at| *at)) else { return };
            let to = if grew { from + (next - from).rem_euclid(TURN) } else { from - (from - next).rem_euclid(TURN) };
            if to != from {
                at.replace(to);
                spring(&turn, to, motion::GENTLE);
            }
        });
        let reel = resized(text(REEL), style).tabular_nums().text_center().flex_shrink(0.0).text_color(paint);
        tile(view().bind_opacity(&seen))
            .child(view().h(move || style().line_height).overflow_hidden().mask_linear(deg(180.0), soft).child(reel.bind_transform(TransformKind::TranslateY, &turn.modulo(TURN).mul(&line))))
            .into_element()
    };
    view()
        .flex_row()
        .accessibility_elements_hidden(true)
        .child(each(move || reading.with(|(shown, _)| cells(shown)), |cell: &Cell| *cell, cell))
}

/// `value` rounded to `decimals`, with its sign when `signed`, and which way it goes: the one text and direction every part shows.
fn read(value: f64, decimals: usize, signed: bool) -> (String, Ordering) {
    if !value.is_finite() {
        return (String::from("–"), Ordering::Equal);
    }
    let rounded = format!("{value:.decimals$}");
    if !rounded.contains(|c: char| c.is_ascii_digit() && c != '0') {
        return (rounded.trim_start_matches('-').to_string(), Ordering::Equal);
    }
    if signed { (format!("{value:+.decimals$}"), value.total_cmp(&0.0)) } else { (rounded, Ordering::Equal) }
}

/// A figure that shrinks to the width it is given; screen readers hear its label, number and unit.
#[component]
pub fn NumberDisplay(props: NumberDisplayProps) -> impl IntoElement {
    let size = props.size;
    let shown = computed(move || read(props.value.get(), props.decimals.get().min(f64::DIGITS) as usize, props.variant.get() == NumberDisplayVariant::Delta));
    let way = move || shown.with(|(_, way)| *way);
    let tone = move || match way() {
        Ordering::Less => color::destructive(),
        Ordering::Equal => color::foreground(),
        Ordering::Greater => color::success(),
    };
    let down = move || if way() == Ordering::Less { 90.0 } else { 0.0 };
    let tilt = animated_value(untracked(down));
    effect(move || spring(&tilt, down(), motion::SNAP));
    let arrow = dynamic(move || (way() != Ordering::Equal).then(|| view().self_center().bind_transform(TransformKind::Rotate, &tilt).child(icon().glyph(IconGlyph::ArrowUpRight).size(size))));
    let digits = rolling(move || shown.with(|(words, _)| words.clone()), move || figure(size.get()), move |_| tone(), |digit| digit);
    view()
        .gap(space::S1)
        .items_start()
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .min_h(auto())
        .accessible(true)
        .label(move || SharedString::from(format!("{} {} {}", props.label.get(), shown.with(|(words, _)| words.clone()), props.unit.get()).trim().to_string()))
        .child(dynamic(move || props.label.with(|l| says(l)).then(|| around(text(props.label).number_of_lines(1)))))
        .child(
            view()
                .flex_row()
                .items_baseline()
                .max_w(relative(1.0))
                .gap(space::S1)
                .text_color(tone)
                .child(arrow)
                .child(fitted(digits))
                .child(unit_after(props.unit)),
        )
}
