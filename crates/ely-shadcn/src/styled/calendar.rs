//! 0199 Calendar: a month of days to pick one or a range from, by a press or the arrows.

use std::time::Duration;

use chrono::{Datelike, NaiveDate, NaiveDateTime, Timelike};
use nsh_base::{CalendarEntry, CalendarItemKind, CalendarValue, Date, Matcher};
use nsh_core::{element::StyleRefinement, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        icon::{IconGlyph, icon},
        look::{faded, ringed, says},
        text::{measure, typeset},
    },
    tokens::{TypeStyle, color, motion, radius, shadow, size, space, stroke, text},
};

/// The look of a [`Calendar`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CalendarVariant {
    /// A card with a border.
    #[default]
    Default,
    /// No surface of its own, for a card or a popover that has one.
    Ghost,
}

/// The props of [`Calendar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CalendarProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The picked day, `2026-12-09`; a range as `start/end`, `/` for an empty one.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// What screen readers call the previous and the next month buttons.
    #[prop(default)]
    pub controls: Prop<Vec<SharedString>>,
    /// The seven weekday names, Sunday first.
    #[prop(default)]
    pub weekdays: Prop<Vec<SharedString>>,
    /// The twelve month names, January first.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CalendarVariant>,
}

/// What a [`Calendar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CalendarEvent {
    /// A day or a whole range was picked, in the shape of `value`.
    Change(String),
}

/// The last year an ISO date has room for.
pub(crate) const LAST_YEAR: i32 = 9999;

/// The days an ISO date has no room for, which take no press.
pub(crate) fn beyond() -> Option<Matcher> {
    Some(Matcher::interval(NaiveDate::from_ymd_opt(0, 1, 1), NaiveDate::from_ymd_opt(LAST_YEAR, 12, 31)))
}

/// A range's ends in order, however they are given.
pub(crate) fn ordered<T: PartialOrd>(a: Option<T>, b: Option<T>) -> (Option<T>, Option<T>) {
    if a.is_some() && b.is_some() && a > b { (b, a) } else { (a, b) }
}

/// The number `text` writes in exactly `width` digits.
pub(crate) fn figures(text: &str, width: usize) -> Option<u32> {
    text.parse().ok().filter(|_| text.len() == width && text.bytes().all(|b| b.is_ascii_digit()))
}

/// An ISO date, or none when empty; a malformed one is logged.
pub(crate) fn day(text: &str) -> Option<NaiveDate> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let read = NaiveDate::parse_from_str(text, "%Y-%m-%d").ok().filter(|d| (0..=LAST_YEAR).contains(&d.year()) && d.format("%Y-%m-%d").to_string() == text);
    if read.is_none() {
        log::error!("calendar: `{text}` is not an ISO date");
    }
    read
}

/// `value` as a calendar value: `start/end` is a range.
fn parse(value: &str) -> Date {
    match value.split_once('/') {
        Some((a, b)) => {
            let (from, to) = ordered(day(a), day(b));
            Date::Range(from, to)
        }
        None => Date::Single(day(value)),
    }
}

/// A calendar value in the shape `parse` reads.
fn format(value: &Date) -> String {
    let iso = |d: &Option<NaiveDate>| d.map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default();
    match value {
        Date::Single(d) => iso(d),
        Date::Range(a, b) => format!("{}/{}", iso(a), iso(b)),
    }
}

/// Local wall-clock time: the engine's clock, the browser's offset on the web.
pub(crate) fn local_now() -> NaiveDateTime {
    let ms = nsh_core::time::unix_ms();
    let utc = chrono::DateTime::from_timestamp_millis(ms as i64).unwrap_or_default();
    #[cfg(not(target_arch = "wasm32"))]
    {
        use chrono::TimeZone;
        chrono::Local.from_utc_datetime(&utc.naive_utc()).naive_local()
    }
    #[cfg(target_arch = "wasm32")]
    {
        #[link(wasm_import_module = "nsh")]
        unsafe extern "C" {
            fn local_offset(ms: f64) -> f64;
        }
        // SAFETY: a pure host function of nsh.js.
        let east = unsafe { local_offset(ms) };
        (utc + chrono::TimeDelta::seconds(east as i64)).naive_utc()
    }
}

/// [`local_now`] to the minute, following the clock.
pub(crate) fn clock() -> Signal<NaiveDateTime> {
    let now = signal(local_now());
    set_interval(Duration::from_millis(motion::TICK as u64), move || {
        let (next, before) = (local_now(), now.get_untracked());
        if (next.date(), next.hour(), next.minute()) != (before.date(), before.hour(), before.minute()) {
            now.set(next);
        }
    });
    now
}

/// The side of a day's cell: 32 pt, 44 pt on touch screens.
pub(crate) fn side() -> Points {
    touch_height(size::CONTROL_SMALL)
}

/// The width of a month of days.
pub(crate) fn month_width() -> Points {
    side() * 7.0
}

/// The room beside a month: less on touch screens, so that a narrow phone has whole days.
pub(crate) fn beside() -> Points {
    if is_desktop() { space::S3 } else { space::S1 }
}

/// A panel of cells that stands on the page: a card, or no surface when `ghost`, as wide as `inside`.
pub(crate) fn panel(inside: Points, ghost: impl Fn() -> bool + Copy + 'static) -> View {
    let rim = move || if ghost() { space::S0 } else { beside() + stroke::BORDER };
    view()
        .self_start()
        .max_w(relative(1.0))
        .w(move || inside + rim() * 2.0)
        .px(move || if ghost() { space::S0 } else { beside() })
        .py(move || if ghost() { space::S0 } else { space::S3 })
        .style_when(move || !ghost(), |s| s.rounded(radius::LG).border(stroke::BORDER).border_color(color::border).bg(color::card).shadow(shadow::SM))
}

/// The classes of a calendar's item: a range's days carry its band, rounded where the range or the week ends.
pub(crate) fn band() -> SharedString {
    let (left, right) = (format!("rounded-l-[{}px]", radius::MD.0), format!("rounded-r-[{}px]", radius::MD.0));
    let mut classes = format!("group first:{left} last:{right}");
    for range in ["range", "range-preview"] {
        for (part, corner) in [("start", left.as_str()), ("middle", ""), ("end", right.as_str())] {
            classes.push_str(&format!(" data-{range}-{part}:bg-accent"));
            if !corner.is_empty() {
                classes.push_str(&format!(" data-{range}-{part}:{corner}"));
            }
        }
    }
    classes.into()
}

/// The classes of what an item shows by its state: filled once picked, but for the days between a range's ends.
fn picked() -> SharedString {
    let weight = text::LABEL.weight;
    format!(
        "group-aria-selected:bg-primary group-aria-selected:text-primary-foreground group-aria-selected:font-[{weight}] \
         group-data-range-middle:bg-transparent group-data-range-middle:text-accent-foreground group-data-range-middle:font-[{}] {}",
        text::BODY.weight,
        faded().replace("disabled:", "group-disabled:")
    )
    .into()
}

/// An item takes an equal share of its row; what it shows has the look.
pub(crate) fn cell(style: StyleRefinement) -> StyleRefinement {
    style.flex_1()
}

/// The rows of a calendar stand 8 pt apart.
pub(crate) fn rows(style: StyleRefinement) -> StyleRefinement {
    style.gap(space::S2)
}

/// The box of what an item shows, as tall as a cell, shaded under a pointer.
fn face(style: TypeStyle) -> View {
    state_transition(typeset(view(), style))
        .h(side())
        .items_center()
        .justify_center()
        .rounded(radius::MD)
        .border(stroke::BORDER)
        .border_color(AdaptiveColor::TRANSPARENT)
        .group_hover(|s| s.bg(color::accent))
        .group_focus_visible(ringed)
}

/// What a calendar's item shows: names from the copy, chevrons, the day's number; `lean` centers the month and the year together.
pub(crate) fn item(e: &CalendarEntry, weekdays: Prop<Vec<SharedString>>, months: Prop<Vec<SharedString>>, lean: Signal<f32>) -> View {
    let name = |names: Prop<Vec<SharedString>>, at: usize| move || names.with(|n| n.get(at).cloned().unwrap_or_default());
    let number = e.value;
    let arrow = |glyph: IconGlyph| face(text::BODY).w(side()).text_color(color::foreground).child(icon().glyph(glyph).size(Size::Small));
    let title = |words: View| face(text::LABEL).px(space::S1_5).text_color(color::foreground).app_class(Some(SharedString::from("group-aria-selected:bg-accent"))).child(words).translate_x(move || px(lean.get()));
    let choice = |words: View| face(text::BODY).text_color(color::foreground).app_class(Some(picked())).child(words);
    match e.kind {
        CalendarItemKind::Previous => view().items_start().child(arrow(IconGlyph::ChevronLeft)),
        CalendarItemKind::Next => view().items_end().child(arrow(IconGlyph::ChevronRight)),
        CalendarItemKind::Weekday => {
            view().h(space::S8).items_center().justify_center().child(typeset(text(name(weekdays, number as usize)).number_of_lines(1), text::CAPTION).text_color(color::muted_foreground))
        }
        CalendarItemKind::MonthToggle => {
            let (at, year) = (e.month.saturating_sub(1) as usize, e.year.to_string());
            effect(move || lean.set((measure(&name(months, at)(), text::LABEL) - measure(&year, text::LABEL)) / 2.0));
            view().items_end().child(title(view().child(text(name(months, at)).number_of_lines(1))))
        }
        CalendarItemKind::YearToggle => view().items_start().child(title(view().child(text(number.to_string()).tabular_nums()))),
        CalendarItemKind::Month => choice(view().child(text(name(months, number.saturating_sub(1) as usize)).number_of_lines(1))),
        CalendarItemKind::Year => choice(view().child(text(number.to_string()).tabular_nums())),
        CalendarItemKind::Day => {
            let words = view().child(text(number.to_string()).tabular_nums());
            choice(words)
                .when(e.outside, |v| v.text_color(color::muted_foreground))
                .when(e.today, |v| v.bg(color::accent).font_weight(FontWeight(text::LABEL.weight)))
        }
    }
}

/// A calendar: the month and the year in its header open the months and the years to pick from.
#[component]
pub fn Calendar(props: CalendarProps, cx: Scope<CalendarEvent>) -> impl IntoElement {
    let chosen = signal(parse(&props.value.get_untracked()));
    effect(move || chosen.set(parse(&props.value.get())));
    let lean = signal(0.0_f32);
    let grid = nsh_base::calendar()
        .value(move || CalendarValue::Controlled(chosen.get()))
        .range(move || props.value.with(|v| v.contains('/')))
        .previous_accessibility_label(move || props.controls.with(|c| c.first().filter(|w| says(w)).cloned()))
        .next_accessibility_label(move || props.controls.with(|c| c.get(1).filter(|w| says(w)).cloned()))
        .disabled_matcher(beyond())
        .header_style(|s| s.pb(space::S1))
        .body_style(rows)
        .month_style(rows)
        .item_class(Some(band()))
        .item_style(cell)
        .render_item(move |e: &CalendarEntry| item(e, props.weekdays, props.months, lean))
        .on_change(move |value: &Date| {
            chosen.set(*value);
            cx.emit(CalendarEvent::Change(format(value)));
        })
        .on_change_start(move |value: &Date| chosen.set(*value));
    panel(month_width(), move || props.variant.get() == CalendarVariant::Ghost).role(AccessibilityRole::Group).label(props.label).child(grid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_range_runs_forward_however_it_is_given() {
        assert_eq!(format(&parse("2026-12-18/2026-12-08")), "2026-12-08/2026-12-18");
        for value in ["2026-12-08/2026-12-18", "2026-12-08/", "/2026-12-08", "/", "2026-12-08", ""] {
            assert_eq!(format(&parse(value)), value);
        }
        for odd in ["+12026-01-01", "2026-+1-+2", "2026-1-2", "+2026-01-02"] {
            assert_eq!(day(odd), None, "{odd}");
        }
    }
}
