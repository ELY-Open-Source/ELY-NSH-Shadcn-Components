//! 0208 AgendaView: the coming events day by day, a heading for each day and a row for each event.

use chrono::{Datelike, NaiveDate, NaiveTime};
use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        badge::{BadgeVariant, badge},
        calendar::{clock, day},
        look::ringed,
        text::typeset,
        time_picker::time,
        week_view::series,
    },
    tokens::{TypeStyle, color, radius, shadow, size, space, stroke, text},
};

/// The look of an [`AgendaView`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AgendaViewVariant {
    /// The detail under each title.
    #[default]
    Default,
    /// One line for each event: its time and its title.
    Compact,
}

/// The props of [`AgendaView`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgendaViewProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// Each event: its date (`2026-12-09`), from and to (`09:00`), title, detail, and the chart color of its mark (`1` to `5`; left out, `1`).
    #[prop(default)]
    pub events: Prop<Vec<Vec<SharedString>>>,
    /// The seven weekday names, Sunday first.
    #[prop(default)]
    pub weekdays: Prop<Vec<SharedString>>,
    /// The twelve month names, January first.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// The mark on today's heading.
    #[prop(default)]
    pub today: Prop<SharedString>,
    /// Shown without events.
    #[prop(default)]
    pub empty: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AgendaViewVariant>,
}

/// What an [`AgendaView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgendaViewEvent {
    /// An event was pressed: its index in `events`.
    #[args(index)]
    Select(u32),
}

/// An event read from its fields.
#[derive(Clone, PartialEq)]
struct Entry {
    at: usize,
    date: NaiveDate,
    from: NaiveTime,
    to: NaiveTime,
    title: SharedString,
    detail: SharedString,
    series: SharedString,
}

/// The events by day, each day's by time; a malformed one is logged and left out.
fn days(events: &[Vec<SharedString>]) -> Vec<(NaiveDate, Vec<Entry>)> {
    let mut all: Vec<Entry> = events
        .iter()
        .enumerate()
        .filter_map(|(at, e)| {
            let field = |i: usize| e.get(i).cloned().unwrap_or_default();
            let entry = (|| Some(Entry { at, date: day(&field(0))?, from: time(&field(1))?, to: time(&field(2))?, title: field(3), detail: field(4), series: field(5) }))();
            if entry.is_none() {
                log::error!("agenda view: event {at} needs a date, HH:MM from and to: {e:?}");
            }
            entry
        })
        .collect();
    all.sort_by_key(|e| (e.date, e.from));
    let mut days: Vec<(NaiveDate, Vec<Entry>)> = Vec::new();
    for entry in all {
        match days.last_mut() {
            Some((date, list)) if *date == entry.date => list.push(entry),
            _ => days.push((entry.date, vec![entry])),
        }
    }
    days
}

/// A day's heading in its names, `Wed, Dec 9`; without a month name the ISO date.
fn title(date: NaiveDate, weekday: &str, month: &str) -> String {
    let day = if month.is_empty() { date.to_string() } else { format!("{month} {}", date.day()) };
    if weekday.is_empty() { day } else { format!("{weekday}, {day}") }
}

/// The room for a row's times, `09:00–10:30`.
const TIMES: Points = Points(space::S16.0 + space::S5.0);

/// An agenda; a press on a row marks it as the one open.
#[component]
pub fn AgendaView(props: AgendaViewProps, cx: Scope<AgendaViewEvent>) -> impl IntoElement {
    let compact = move || props.variant.get() == AgendaViewVariant::Compact;
    let days = computed(move || props.events.with(|e| days(e)));
    let chosen = signal(None::<usize>);
    let now = clock();
    let today = computed(move || now.get().date());
    let row = move |e: Entry| {
        let at = e.at;
        let on = move || chosen.get() == Some(at);
        let times = format!("{}–{}", e.from.format("%H:%M"), e.to.format("%H:%M"));
        let detail = (!compact() && !e.detail.is_empty()).then(|| typeset(text(e.detail.clone()).number_of_lines(1), text::BODY).text_color(color::muted_foreground));
        let button = nsh_base::button()
            .accessibility_label(Some(SharedString::from(format!("{} {}", e.title, times))))
            .accessibility_hint(Some(e.detail.clone()).filter(|d| !d.is_empty()))
            .selected(move || on())
            .on_press(move || {
                chosen.set(Some(at));
                cx.emit(AgendaViewEvent::Select(at as u32));
            })
            .flex_row()
            .gap(space::S3)
            .min_h(touch_height(size::CONTROL))
            .px(space::S3)
            .py(space::S2)
            .rounded(radius::MD)
            .border(stroke::BORDER)
            .border_color(move || if on() { color::input() } else { AdaptiveColor::TRANSPARENT })
            .bg(move || if on() { color::accent() } else { AdaptiveColor::TRANSPARENT })
            .hover(|s| s.bg(color::accent))
            .focus_visible(ringed)
            .child(typeset(text(times).number_of_lines(1), TypeStyle { line_height: text::BODY.line_height, ..text::CAPTION }).w(TIMES).tabular_nums().text_color(color::muted_foreground))
            .child(view().w(stroke::LINE).self_stretch().rounded(radius::FULL).bg(series(&e.series)))
            .child(view().flex_1().child(typeset(text(e.title).number_of_lines(1), text::LABEL).text_color(color::foreground)).child(detail));
        state_transition(button)
    };
    let heading = move |date: NaiveDate| {
        let name = |names: Prop<Vec<SharedString>>, at: usize| names.with(|n| n.get(at).cloned().unwrap_or_default());
        let weekday = name(props.weekdays, date.weekday().num_days_from_sunday() as usize);
        let month = name(props.months, date.month0() as usize);
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .h(size::CONTROL)
            .px(space::S3)
            .child(typeset(text(title(date, &weekday, &month)), text::LABEL).role(AccessibilityRole::Header).text_color(color::foreground))
            .child((date == today.get() && !props.today.with(|t| t.is_empty())).then(|| view().child(badge().label(props.today).variant(BadgeVariant::Secondary).size(Size::Small))))
    };
    let content = move || {
        let days = days.get();
        if days.is_empty() {
            return view().px(space::S6).py(space::S10).child(typeset(text(props.empty), text::BODY).text_center().text_color(color::muted_foreground)).into_element();
        }
        let day = |(i, (date, list)): (usize, (NaiveDate, Vec<Entry>))| {
            view().p(space::S2).when(i > 0, |v| v.border_t(stroke::BORDER).border_color(color::border)).child(heading(date)).children(list.into_iter().map(row).collect::<Vec<_>>())
        };
        view().children(days.into_iter().enumerate().map(day).collect::<Vec<_>>()).into_element()
    };
    view()
        .role(AccessibilityRole::List)
        .label(props.label)
        .w_full()
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(color::card)
        .shadow(shadow::SM)
        .overflow_hidden()
        .child(dynamic(content))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heading_leaves_out_the_names_not_given() {
        let date = day("2026-12-09").unwrap();
        assert_eq!(title(date, "Wed", "Dec"), "Wed, Dec 9");
        assert_eq!(title(date, "", "Dec"), "Dec 9");
        assert_eq!(title(date, "Wed", ""), "Wed, 2026-12-09");
        assert_eq!(title(date, "", ""), "2026-12-09");
    }
}
