//! 0200 DatePicker: a box like a select's whose calendar drops from it, a sheet on phones.

use chrono::{Datelike, NaiveDateTime, NaiveTime};
use nsh_base::{CalendarEntry, DatePickerValue, DateTime, PickedDate, TimePrecision};
use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::state_transition,
    styled::{
        calendar::{band, beside, beyond, cell, day, item, month_width, ordered, rows},
        icon::{IconGlyph, IconVariant, icon},
        look::{popup, popup_away, raised, says, scrim_style},
        text::typeset,
        text_field::{caption, entry_type, field_box, field_height},
        time_picker::{segment, segment_states, segments_height, separator},
    },
    tokens::{color, opacity, radius, shadow, space, stroke, text},
};

/// The look of a [`DatePicker`]; `single` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DatePickerVariant {
    /// One date.
    #[default]
    Single,
    /// Alias 0201 DateRangePicker: a start and an end, a band over the days between.
    Range,
    /// Alias 0203 DateTimePicker: a date and a time of day, set under the month.
    Time,
}

/// The props of [`DatePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DatePickerProps {
    /// The label above the box; screen readers name the box by it.
    pub label: Prop<SharedString>,
    /// The date, `2026-12-09`; `start/end` for a range, `2026-12-09T09:30` with a time.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The words, in order: what screen readers call the previous month, next month and clear buttons, the time's label, the placeholder.
    #[prop(default)]
    pub words: Prop<Vec<SharedString>>,
    /// The seven weekday names, Sunday first.
    #[prop(default)]
    pub weekdays: Prop<Vec<SharedString>>,
    /// The twelve month names, January first; without them the box shows ISO dates.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// What there is to pick.
    #[prop(default)]
    pub variant: Prop<DatePickerVariant>,
    /// The box height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No opening.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`DatePicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DatePickerEvent {
    /// The value changed, in the shape of `value`; empty once cleared.
    Change(String),
}

/// A date with an optional `THH:MM` time.
fn moment(text: &str) -> Option<NaiveDateTime> {
    match text.split_once('T') {
        Some((d, t)) => Some(day(d)?.and_time(NaiveTime::parse_from_str(t.trim(), "%H:%M").inspect_err(|e| log::error!("date picker: `{t}` is not HH:MM: {e}")).ok()?)),
        None => day(text).map(|d| d.and_time(NaiveTime::MIN)),
    }
}

/// `value` as a picker value: `start/end` is a range.
fn parse(value: &str) -> DateTime {
    match value.split_once('/') {
        Some((a, b)) => {
            let (from, to) = ordered(moment(a), moment(b));
            DateTime::Range(from, to)
        }
        None => DateTime::Single(moment(value)),
    }
}

/// A picker value as `parse` reads it, empty without a date.
fn format(value: &DateTime, time: bool) -> String {
    let at = |v: &Option<NaiveDateTime>| v.map(|v| v.format(if time { "%Y-%m-%dT%H:%M" } else { "%Y-%m-%d" }).to_string()).unwrap_or_default();
    match value {
        DateTime::Single(v) => at(v),
        DateTime::Range(None, None) => String::new(),
        DateTime::Range(a, b) => format!("{}/{}", at(a), at(b)),
    }
}

/// A picker value as the box shows it, none without a date: `Dec 9, 2026` in the names of `months`, else as an ISO date.
fn shown(value: &DateTime, time: bool, months: &[SharedString]) -> Option<String> {
    let at = |v: NaiveDateTime, year: bool| {
        let (date, comma) = match months.get(v.month0() as usize).filter(|month| says(month)) {
            Some(month) if year => (format!("{month} {}, {}", v.day(), v.year()), ","),
            Some(month) => (format!("{month} {}", v.day()), ","),
            None => (v.format("%Y-%m-%d").to_string(), ""),
        };
        if time { format!("{date}{comma} {}", v.format("%H:%M")) } else { date }
    };
    match *value {
        DateTime::Single(v) => v.map(|v| at(v, true)),
        DateTime::Range(a, None) => a.map(|a| format!("{} –", at(a, true))),
        DateTime::Range(None, Some(b)) => Some(format!("– {}", at(b, true))),
        DateTime::Range(Some(a), Some(b)) => Some(format!("{} – {}", at(a, a.year() != b.year()), at(b, true))),
    }
}

/// `value` as NSH takes it: to it a range without a start is empty, so an end alone goes as that one day.
fn held(value: DateTime) -> DateTime {
    match value {
        DateTime::Range(None, Some(end)) => DateTime::Range(Some(end), Some(end)),
        other => other,
    }
}

/// A press, Return or Space opens the calendar; a day, or a range's second, sets the value and closes it; Delete clears it.
#[component]
pub fn DatePicker(props: DatePickerProps, cx: Scope<DatePickerEvent>) -> impl IntoElement {
    let (variant, size, disabled) = (props.variant, props.size, props.disabled);
    let chosen = signal(parse(&props.value.get_untracked()));
    // The last value the app gave or heard of, which a range left without its end goes back to.
    let whole = stored(chosen.get_untracked());
    effect(move || {
        chosen.set(parse(&props.value.get()));
        whole.replace(chosen.get_untracked());
    });
    let open = signal(false);
    effect(move || {
        if disabled.get() {
            open.set(false);
            chosen.set(whole.get());
        }
    });
    let word = move |at: usize| props.words.with(|w| w.get(at).filter(|w| !w.trim().is_empty()).cloned());
    let timed = move || variant.get() == DatePickerVariant::Time;
    let words = computed(move || props.months.with(|m| shown(&chosen.get(), timed(), m)).map(SharedString::from));
    let clearable = move || word(2).is_some() && !disabled.get();
    let lean = signal(0.0_f32);
    let picker = dynamic(move || {
        let at = size.get();
        let entry = entry_type(at);
        let room = touch_height(space::S5);
        let trigger = field_box(view(), size, Prop::from(false), disabled)
            .h(touch_height(field_height(at)))
            .style_when(open, |s| s.border_color(color::ring))
            .child(icon().glyph(IconGlyph::Calendar).variant(IconVariant::Muted).size(Size::Small))
            .child(
                typeset(text(move || words.get().or_else(|| word(4)).unwrap_or_default()).number_of_lines(1), entry)
                    .flex_1()
                    .tabular_nums()
                    .text_color(move || if words.with(Option::is_some) { color::foreground() } else { color::muted_foreground() }),
            )
            .child(dynamic(move || (clearable() && words.with(Option::is_some)).then(|| view().w(room - space::S1))));
        nsh_base::date_picker()
            .relative()
            // Room for a finger beside the clear button.
            .min_w(move || if clearable() && words.with(Option::is_some) { space::S2 + room + touch_min() } else { space::S0 })
            .value(move || DatePickerValue::Controlled(held(chosen.get())))
            .range(move || variant.get() == DatePickerVariant::Range)
            .time_precision(move || timed().then_some(TimePrecision::Minute))
            .disabled(disabled)
            .accessibility_label(move || Some(props.label.get()))
            .cleanable(clearable)
            .clear_button_accessibility_label(move || word(2))
            .clear_button(icon().glyph(IconGlyph::Close).variant(IconVariant::Muted).size(Size::Small))
            .clear_button_style(move |s| s.absolute().top(space::S0).bottom(space::S0).right(space::S2).w(room).items_center().justify_center())
            .previous_accessibility_label(move || word(0))
            .next_accessibility_label(move || word(1))
            .offset(space::S1)
            // As wide as the calendar, however wide the box is.
            .popup_class(is_desktop().then(|| SharedString::from("min-w-0!")))
            .popup_style(|s| popup(s).p(space::S0))
            .popup_starting_style(popup_away)
            .popup_ending_style(popup_away)
            .backdrop_style(scrim_style)
            .content_style(|s| s.px(beside()).py(space::S3))
            .disabled_matcher(beyond())
            .calendar_style(|s| s.w(month_width()).self_center())
            .header_style(|s| s.pb(space::S1))
            .body_style(rows)
            .month_style(rows)
            .item_class(Some(band()))
            .item_style(cell)
            .render_item(move |e: &CalendarEntry| item(e, props.weekdays, props.months, lean))
            .time_label(typeset(text(move || word(3).unwrap_or_default()), text::LABEL).text_color(color::popover_foreground))
            .time_accessibility_label(move || word(3).or_else(|| Some(props.label.get())))
            .time_style(|s| s.gap(space::S4).mt(space::S3).pt(space::S3).px(space::S3 - beside()).border_t(stroke::BORDER).border_color(color::border))
            .time_field_class(Some(SharedString::from(format!("border-input focus-within:border-ring focus-within:ring-[{}px] focus-within:ring-ring/{}", stroke::RING.0, opacity::RING * 100.0))))
            .time_field_style(|s| s.items_center().h(segments_height(Size::Small)).px(space::S2).rounded(radius::MD).border(stroke::BORDER).bg(raised).shadow(shadow::XS))
            .segment_class(Some(segment_states()))
            .segment_style(|s| segment(s, Size::Small))
            .separator_style(separator)
            .trigger(state_transition(trigger))
            .on_open_change(move |e: &nsh_base::DatePickerEvent| {
                if let nsh_base::DatePickerEvent::OpenChange(next, _) = e {
                    open.set(*next);
                    if !next && matches!(chosen.get_untracked(), DateTime::Range(_, None)) {
                        chosen.set(whole.get());
                    }
                }
            })
            .on_change_start(move |v: &PickedDate| chosen.set(v.value))
            .on_change(move |v: &PickedDate| {
                chosen.set(v.value);
                whole.replace(v.value);
                cx.emit(DatePickerEvent::Change(format(&v.value, timed())));
            })
    });
    view().gap(space::S2).child(caption(text(props.label).number_of_lines(1))).child(picker)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn months() -> Vec<SharedString> {
        ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"].map(SharedString::from).to_vec()
    }

    #[test]
    fn the_box_reads_in_the_month_names() {
        let read = |value: &str, time| shown(&parse(value), time, &months());
        assert_eq!(read("2026-12-09", false).as_deref(), Some("Dec 9, 2026"));
        assert_eq!(read("2026-12-09T09:30", true).as_deref(), Some("Dec 9, 2026, 09:30"));
        assert_eq!(read("2026-12-01/2026-12-03", false).as_deref(), Some("Dec 1 – Dec 3, 2026"));
        assert_eq!(read("2026-12-30/2027-01-02", false).as_deref(), Some("Dec 30, 2026 – Jan 2, 2027"));
        assert_eq!(read("2026-12-01/", false).as_deref(), Some("Dec 1, 2026 –"));
        assert_eq!(read("", false), None);
        assert_eq!(read("/", false), None);
    }

    #[test]
    fn a_month_without_a_name_reads_as_an_iso_date() {
        assert_eq!(shown(&parse("2026-12-09"), false, &vec![" ".into(); 12]).as_deref(), Some("2026-12-09"));
    }

    #[test]
    fn a_value_is_reported_as_it_is_given() {
        for value in ["2026-12-09", "2026-12-01/2026-12-03", ""] {
            assert_eq!(format(&parse(value), false), value);
        }
        assert_eq!(format(&parse("2026-12-09T09:30"), true), "2026-12-09T09:30");
        assert_eq!(format(&parse("/"), false), "");
        assert_eq!(format(&parse("2026-12-03/2026-12-01"), false), "2026-12-01/2026-12-03");
    }
}
