//! 0200 DatePicker: a date field whose calendar drops from it, a sheet on phones (reference image 3 DROPDOWN, image 9 db grid).

use chrono::{NaiveDateTime, NaiveTime};
use nsh_base::{CalendarEntry, DatePickerValue, DateTime, PickedDate, TimePrecision};
use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::state_transition,
    styled::{
        calendar::{ITEM, cell, day, item},
        icon::{IconGlyph, IconVariant, icon, side},
        select::{glyph_size, popup, popup_away, turn},
        text::typeset,
        text_field::{caption, entry_type, field_box, field_height},
        time_picker::{SEGMENT, digits, segment, separator},
    },
    tokens::{color, space, text},
};

/// The look of a [`DatePicker`]; `single` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DatePickerVariant {
    /// One date.
    #[default]
    Single,
    /// Alias 0201 DateRangePicker: a start and an end, the days between banded.
    Range,
    /// Alias 0203 DateTimePicker: a date and a time of day, set under the month.
    Time,
}

/// The props of [`DatePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DatePickerProps {
    /// The label above the box, shown upper case; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The date, `2026-12-09`; `start/end` for a range, `2026-12-09T09:30` with a time.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// What screen readers call the previous and next month keys and the clear key, then the time row's label.
    #[prop(default)]
    pub keys: Prop<Vec<SharedString>>,
    /// The seven weekday names, Sunday first.
    #[prop(default)]
    pub weekdays: Prop<Vec<SharedString>>,
    /// The twelve month names, January first.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DatePickerVariant>,
    /// The box height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No opening; drawn gray with a dashed border.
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
        Some((a, b)) => DateTime::Range(moment(a), moment(b)),
        None => DateTime::Single(moment(value)),
    }
}

/// A picker value as `parse` reads it, or as the box shows it with `shown`.
fn format(value: &DateTime, time: bool, shown: bool) -> String {
    let at = |v: &Option<NaiveDateTime>| match v {
        Some(v) if time => v.format(if shown { "%Y-%m-%d %H:%M" } else { "%Y-%m-%dT%H:%M" }).to_string(),
        Some(v) => v.format("%Y-%m-%d").to_string(),
        None => String::new(),
    };
    match value {
        DateTime::Single(v) => at(v),
        DateTime::Range(a, b) => format!("{}{}{}", at(a), if shown { " – " } else { "/" }, at(b)),
    }
}

/// A date picker: the chevron turns as the month drops; picked days fill in ink, a range's middle bands muted.
#[component]
pub fn DatePicker(props: DatePickerProps, cx: Scope<DatePickerEvent>) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let chosen = signal(parse(&props.value.get_untracked()));
    effect(move || chosen.set(parse(&props.value.get())));
    let open = signal(false);
    let key = move |at: usize| props.keys.with(|k| k.get(at).cloned());
    let timed = move || variant.get() == DatePickerVariant::Time;
    let shown = computed(move || format(&chosen.get(), timed(), true));
    let picker = dynamic(move || {
        let at = size.get();
        let range = variant.get() == DatePickerVariant::Range;
        let entry = entry_type(at);
        let blank = if range { "0000-00-00 – 0000-00-00" } else if timed() { "0000-00-00 00:00" } else { "0000-00-00" };
        let empty = move || shown.with(|s| s.trim_matches(|c| c == ' ' || c == '–').is_empty());
        let trigger = field_box(view(), size, Prop::from(false), props.disabled)
            .h(touch_height(field_height(at)))
            .child(
                text(move || if empty() { blank.into() } else { shown.get() })
                    .number_of_lines(1)
                    .flex_grow(1.0)
                    .flex_shrink(1.0)
                    .font_family(entry.font)
                    .text_size(entry.size)
                    .text_color(move || if empty() { color::muted_foreground() } else { color::card_foreground() }),
            )
            .child(dynamic(move || (!empty() && key(2).is_some()).then(|| view().w(space::S5))))
            .child(turn(view(), open).child(icon().glyph(IconGlyph::ChevronDown).variant(IconVariant::Muted).size(glyph_size(at))));
        let glyph = side(Size::Small);
        nsh_base::date_picker()
            .relative()
            .value(move || DatePickerValue::Controlled(chosen.get()))
            .range(range)
            .time_precision(move || timed().then_some(TimePrecision::Minute))
            .disabled(props.disabled)
            .accessibility_label(move || Some(props.label.get()))
            .cleanable(move || key(2).is_some())
            .clear_button_accessibility_label(move || key(2))
            .clear_button(icon().glyph(IconGlyph::Close).variant(IconVariant::Muted).size(Size::Small))
            .clear_button_style(|s| s.absolute().top(space::S0).bottom(space::S0).right(space::S6).items_center().justify_center())
            .clear_button_class("hover:text-foreground")
            .previous_accessibility_label(move || key(0))
            .next_accessibility_label(move || key(1))
            .offset(space::S1)
            .popup_style(popup)
            .popup_starting_style(popup_away)
            .popup_ending_style(popup_away)
            .backdrop_style(|s| s.bg(color::background).opacity(0.6))
            .content_style(|s| s.gap(space::S2).p(space::S3))
            .header_style(|s| s.flex_row().items_center().gap(space::S1).pb(space::S2))
            .body_style(|s| s.gap(space::S3))
            .month_style(|s| s.flex_1())
            .row_style(|s| s.flex_row())
            .item_class(Some(SharedString::from(ITEM)))
            .item_style(|s| cell(s, true))
            .render_item(move |e: &CalendarEntry| item(e, props.weekdays, props.months))
            .time_label(typeset(text(move || key(3).unwrap_or_default()), text::LABEL).uppercase().text_color(color::muted_foreground))
            .time_accessibility_label(move || key(3))
            .time_style(|s| s.flex_row().items_center().justify_between().pt(space::S2))
            .time_field_style(|s| s.flex_row().items_center())
            .segment_class(Some(SharedString::from(SEGMENT)))
            .segment_style(move |s| segment(s, at))
            .separator_style(separator)
            .render_segment(digits)
            .trigger(state_transition(trigger.hit_slop(touch_slop(nsh_core::Size::new(glyph, glyph)))))
            .on_open_change(move |e: &nsh_base::DatePickerEvent| {
                if let nsh_base::DatePickerEvent::OpenChange(next, _) = e {
                    open.set(*next);
                }
            })
            .on_change_start(move |v: &PickedDate| chosen.set(v.value))
            .on_change(move |v: &PickedDate| {
                chosen.set(v.value);
                let out = format(&v.value, timed(), false);
                cx.emit(DatePickerEvent::Change(if out == "/" { String::new() } else { out }));
            })
    });
    view().gap(space::S1).child(caption(text(props.label).number_of_lines(1))).child(picker)
}
