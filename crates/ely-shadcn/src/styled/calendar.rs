//! 0199 Calendar: a month of days on a ruled grid, picked by a press or the arrows (reference image 9 db grid, image 1 GRID 8px).

use std::f32::consts::PI;

use chrono::{NaiveDate, NaiveDateTime};
use nsh_base::{CalendarEntry, CalendarItemKind, CalendarValue, Date};
use nsh_core::{TransformKind, element::StyleRefinement, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`Calendar`]; `ruled` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CalendarVariant {
    /// Every day in a hairline cell.
    #[default]
    Ruled,
    /// The days without cell lines.
    Plain,
}

/// The props of [`Calendar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CalendarProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The picked day, `2026-12-09`; a range as `start/end`, `/` for an empty one.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// What screen readers call the previous and the next month keys.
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

/// Theme colors of a calendar item by state: the pick in ink, a range's middle muted, other months gray.
pub(crate) const ITEM: &str = "text-foreground hover:bg-muted aria-selected:bg-primary aria-selected:text-primary-foreground data-range-middle:bg-muted data-range-middle:text-foreground data-range-preview-middle:bg-muted data-outside:text-muted-foreground disabled:text-ely-disabled focus-visible:border-ring";

/// An ISO date, or none when empty; a malformed one is logged.
pub(crate) fn day(text: &str) -> Option<NaiveDate> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    NaiveDate::parse_from_str(text, "%Y-%m-%d").inspect_err(|e| log::error!("calendar: `{text}` is not an ISO date: {e}")).ok()
}

/// `value` as a calendar value: `start/end` is a range.
pub(crate) fn parse(value: &str) -> Date {
    match value.split_once('/') {
        Some((a, b)) => Date::Range(day(a), day(b)),
        None => Date::Single(day(value)),
    }
}

/// A calendar value in the shape `parse` reads.
pub(crate) fn format(value: &Date) -> String {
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

/// A calendar item's box: square cells as tall as a control, hairline ruled or not; colors fade over `FAST` (R4).
pub(crate) fn cell(style: StyleRefinement, ruled: bool) -> StyleRefinement {
    let entry = text::INPUT;
    state_transition(style)
        .items_center()
        .justify_center()
        .min_h(touch_height(size::CONTROL))
        .border(stroke::HAIRLINE)
        .border_color(move || if ruled { color::border() } else { AdaptiveColor::TRANSPARENT })
        .rounded(radius::NONE)
        .font_family(entry.font)
        .text_size(entry.size)
}

/// A name from `names` at `at`, reactive.
fn name(names: Prop<Vec<SharedString>>, at: usize) -> impl Fn() -> SharedString + 'static {
    move || names.with(|n| n.get(at).cloned().unwrap_or_default())
}

/// The content of a calendar item: weekday and month names from the copy, arrows, a vermilion tick under today.
pub(crate) fn item(e: &CalendarEntry, weekdays: Prop<Vec<SharedString>>, months: Prop<Vec<SharedString>>) -> View {
    let cell = view().relative().items_center();
    match e.kind {
        CalendarItemKind::Previous => cell.rotate(Radians(PI)).child(icon().glyph(IconGlyph::ArrowRight).variant(IconVariant::Muted).size(Size::Small)),
        CalendarItemKind::Next => cell.child(icon().glyph(IconGlyph::ArrowRight).variant(IconVariant::Muted).size(Size::Small)),
        CalendarItemKind::Weekday => cell.child(typeset(text(name(weekdays, e.value as usize)), text::MICRO).uppercase().text_color(color::muted_foreground)),
        CalendarItemKind::MonthToggle | CalendarItemKind::Month => {
            let at = if e.kind == CalendarItemKind::Month { e.value } else { e.month as i32 };
            cell.child(typeset(text(name(months, at.saturating_sub(1) as usize)), text::LABEL).uppercase())
        }
        CalendarItemKind::YearToggle | CalendarItemKind::Year => cell.child(typeset(text(e.value.to_string()), text::LABEL)),
        CalendarItemKind::Day => cell.child(text(e.value.to_string())).child(view().absolute().bottom(-space::S1).w(space::S3).h(stroke::BORDER).bg(color::accent).when(!e.today, |v| v.hidden())),
    }
}

/// A calendar: picks fill in ink as the vermilion rule under the grid draws across again.
#[component]
pub fn Calendar(props: CalendarProps, cx: Scope<CalendarEvent>) -> impl IntoElement {
    let ruled = move || props.variant.get() == CalendarVariant::Ruled;
    let chosen = signal(parse(&props.value.get_untracked()));
    effect(move || chosen.set(parse(&props.value.get())));
    let rule = animated_value(1.0);
    let pick = move |value: &Date| {
        chosen.set(*value);
        if !reduce_motion() {
            rule.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::SLOW).easing(motion::OUT));
        }
    };
    let grid = dynamic(move || {
        let ruled = ruled();
        nsh_base::calendar()
            .value(move || CalendarValue::Controlled(chosen.get()))
            .range(move || props.value.with(|v| v.contains('/')))
            .previous_accessibility_label(move || props.controls.with(|c| c.first().cloned()))
            .next_accessibility_label(move || props.controls.with(|c| c.get(1).cloned()))
            .header_style(|s| s.flex_row().items_center().gap(space::S1).pb(space::S2))
            .body_style(|s| s.gap(space::S3))
            .month_style(|s| s.flex_1())
            .row_style(|s| s.flex_row())
            .item_class(Some(SharedString::from(ITEM)))
            .item_style(move |s| cell(s, ruled))
            .render_item(move |e: &CalendarEntry| item(e, props.weekdays, props.months))
            .on_change(move |value: &Date| {
                pick(value);
                cx.emit(CalendarEvent::Change(format(value)));
            })
            .on_change_start(move |value: &Date| pick(value))
    });
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .gap(space::S2)
        .p(space::S3)
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .child(grid)
        .child(view().h(stroke::BORDER).bg(color::accent).origin_left().bind_transform(TransformKind::ScaleX, &rule))
}
