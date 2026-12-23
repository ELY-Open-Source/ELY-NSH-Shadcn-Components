//! 0204 MonthPicker: the twelve months of a year, or twelve years, to pick one from.

use chrono::Datelike;
use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconButtonVariant, icon_button,
    motion::{animate, state_transition},
    styled::{
        calendar::{LAST_YEAR, clock, figures, month_width, panel, side},
        icon::IconGlyph,
        look::{named, ringed},
        text::typeset,
    },
    tokens::{color, motion, opacity, radius, space, stroke, text},
};

/// The look of a [`MonthPicker`]; `month` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MonthPickerVariant {
    /// The months of one year; the buttons turn to another year.
    #[default]
    Month,
    /// Alias 0205 YearPicker: twelve years; the buttons turn to twelve others.
    Year,
}

/// The props of [`MonthPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MonthPickerProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The pick: `2026-12`, or `2026` for years; empty, none.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The twelve month names, January first.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// What screen readers call the previous and the next buttons.
    #[prop(default)]
    pub controls: Prop<Vec<SharedString>>,
    /// What there is to pick.
    #[prop(default)]
    pub variant: Prop<MonthPickerVariant>,
}

/// What a [`MonthPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MonthPickerEvent {
    /// A month or a year was picked, in the shape of `value`.
    Change(String),
}

/// Cells in a row.
const COLUMNS: usize = 3;
/// Cells on a page.
const CELLS: i32 = 12;

/// `value` as a year and a month (`0` for a year alone), none when empty; a malformed one is logged.
fn parse(value: &str) -> Option<(i32, u32)> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    let (y, m) = match value.split_once('-') {
        Some((y, m)) => (y, figures(m, 2).filter(|m| (1..=12).contains(m))),
        None => (value, Some(0)),
    };
    let read = figures(y, 4).map(|y| y as i32).zip(m);
    if read.is_none() {
        log::error!("month picker: `{value}` is not YYYY-MM or YYYY");
    }
    read
}

/// Three cells in a row, in a calendar's look; a page comes in from the side it was turned to.
#[component]
pub fn MonthPicker(props: MonthPickerProps, cx: Scope<MonthPickerEvent>) -> impl IntoElement {
    let years = move || props.variant.get() == MonthPickerVariant::Year;
    let now = clock();
    let today = computed(move || now.get().date());
    let chosen = signal(parse(&props.value.get_untracked()));
    effect(move || chosen.set(parse(&props.value.get())));
    let year = signal(today.get_untracked().year());
    effect(move || year.set(chosen.get().map_or_else(|| today.get_untracked().year(), |(y, _)| y)));
    let first = move || if years() { year.get().div_euclid(CELLS) * CELLS } else { year.get() };
    let (enter, shift) = (animated_value(1.0), animated_value(0.0));
    let target = move |step: i32| if years() { first() + step * CELLS } else { year.get() + step };
    let turn = move |step: i32| {
        year.set(untracked(|| target(step)));
        enter.set(0.0);
        shift.set(step as f32 * space::S2.0);
        animate(&enter, 1.0, motion::BASE, motion::OUT);
        animate(&shift, 0.0, motion::BASE, motion::OUT);
    };
    let turner = move |at: usize, step: i32| {
        let name = move || props.controls.with(|c| c.get(at).cloned().unwrap_or_default());
        named(name, move || {
            icon_button()
                .glyph(if step < 0 { IconGlyph::ChevronLeft } else { IconGlyph::ChevronRight })
                .label(Prop::bind(name))
                .variant(IconButtonVariant::Ghost)
                .disabled(Prop::bind(move || !(0..=LAST_YEAR).contains(&target(step))))
                .on_press(move || turn(step))
        })
    };
    let cell = move |at: usize| {
        let place = move || if years() { (first() + at as i32, 0) } else { (year.get(), at as u32 + 1) };
        let name = move || if years() { Some(place().0).filter(|y| *y <= LAST_YEAR).map(|y| SharedString::from(y.to_string())).unwrap_or_default() } else { props.months.with(|m| m.get(at).cloned().unwrap_or_default()) };
        let on = move || chosen.get() == Some(place());
        let current = move || place().0 == today.get().year() && (years() || place().1 == today.get().month());
        let press = move || {
            let button = nsh_base::button()
                .accessibility_label(move || Some(name()))
                .selected(move || on())
                .on_press(move || {
                    let (y, m) = untracked(place);
                    chosen.set(Some((y, m)));
                    cx.emit(MonthPickerEvent::Change(if untracked(years) { format!("{y:04}") } else { format!("{y:04}-{m:02}") }));
                })
                .h(side())
                .items_center()
                .justify_center()
                .rounded(radius::MD)
                .border(stroke::BORDER)
                .border_color(AdaptiveColor::TRANSPARENT)
                .bg(move || if on() { color::primary() } else if current() { color::accent() } else { AdaptiveColor::TRANSPARENT })
                .hover(|s| s.bg(move || if on() { color::primary().opacity(opacity::HOVER) } else { color::accent() }))
                .focus_visible(ringed)
                .child(
                    typeset(text(name).number_of_lines(1), text::BODY)
                        .tabular_nums()
                        .style_when(move || on() || current(), |s| s.font_weight(FontWeight(text::LABEL.weight)))
                        .text_color(move || if on() { color::primary_foreground() } else { color::foreground() }),
                );
            state_transition(button)
        };
        // A cell without a name leaves its place empty.
        view().flex_1().h(side()).child(named(name, press))
    };
    let title = move || if years() { format!("{} – {}", first(), (first() + CELLS - 1).min(LAST_YEAR)) } else { year.get().to_string() };
    let page = view()
        .gap(space::S1)
        .bind_opacity(&enter)
        .bind_transform(TransformKind::TranslateX, &shift)
        .children((0..CELLS as usize / COLUMNS).map(move |row| view().flex_row().gap(space::S1).children((0..COLUMNS).map(move |c| cell(row * COLUMNS + c)))));
    panel(month_width(), || false)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .gap(space::S2)
        .child(
            view()
                .flex_row()
                .items_center()
                .child(turner(0, -1))
                .child(typeset(text(title), text::LABEL).flex_1().tabular_nums().text_center().text_color(color::foreground))
                .child(turner(1, 1)),
        )
        .child(page)
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn a_value_is_a_year_with_or_without_a_month() {
        assert_eq!(parse("2026-12"), Some((2026, 12)));
        assert_eq!(parse(" 2026 "), Some((2026, 0)));
        assert_eq!(parse(""), None);
        assert_eq!(parse("2026-13"), None);
        for odd in ["2026-00", "2026-+1", "2026-1", "2026-001", "026-01", "+2026-01"] {
            assert_eq!(parse(odd), None, "{odd}");
        }
        assert_eq!(parse("soon"), None);
        assert_eq!(parse("2147483647"), None);
        assert_eq!(parse("10000-01"), None);
        assert_eq!(parse("9999-12"), Some((9999, 12)));
    }
}
