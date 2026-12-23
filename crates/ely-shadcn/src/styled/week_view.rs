//! 0206 WeekView: seven day columns on an hour grid, bookings as blocks at their times, a vermilion line at now (reference image 9 db grid, image 7 time cursor).

use std::time::Duration;

use chrono::{Datelike, Days, NaiveDate, NaiveTime, Timelike};
use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        calendar::{day, local_now},
        text::typeset,
        time_picker::time,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`WeekView`]; `week` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum WeekViewVariant {
    /// Seven days from `start`.
    #[default]
    Week,
    /// Alias 0207 DayView: the one day of `start`, its blocks full width.
    Day,
}

/// The props of [`WeekView`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WeekViewProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The first day shown, `2026-12-07`; empty, today.
    #[prop(default)]
    pub start: Prop<SharedString>,
    /// Each booking: its day from `start` (`0` to `6`), from and to (`09:00`), title and detail.
    #[prop(default)]
    pub events: Prop<Vec<Vec<SharedString>>>,
    /// The seven weekday names, Sunday first.
    #[prop(default)]
    pub weekdays: Prop<Vec<SharedString>>,
    /// What screen readers call the line at the current time.
    #[prop(default)]
    pub now: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<WeekViewVariant>,
}

/// What a [`WeekView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WeekViewEvent {
    /// A booking was pressed: its index in `events`.
    #[args(index)]
    Select(u32),
}

/// The height of an hour.
const HOUR: Points = space::S8;
/// The hours shown without bookings.
const HOURS: (u32, u32) = (8, 18);
/// The narrowest a day column gets; a week wider than its frame scrolls sideways.
const DAY_LEAST: f32 = space::S9.0 * 1.25;

/// A booking read from its fields.
#[derive(Clone, PartialEq)]
struct Booking {
    day: usize,
    from: NaiveTime,
    to: NaiveTime,
    title: SharedString,
    detail: SharedString,
}

/// The bookings with readable fields; a malformed one is logged and left out.
fn bookings(events: &[Vec<SharedString>]) -> Vec<(usize, Booking)> {
    events
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            let field = |at: usize| e.get(at).cloned().unwrap_or_default();
            let booking = (|| Some(Booking { day: field(0).trim().parse().ok()?, from: time(&field(1))?, to: time(&field(2))?, title: field(3), detail: field(4) }))();
            if booking.is_none() {
                log::error!("week view: booking {i} needs a day, HH:MM from and to: {e:?}");
            }
            booking.map(|b| (i, b))
        })
        .collect()
}

/// A time as hours from midnight.
fn hours(t: NaiveTime) -> f32 {
    t.hour() as f32 + t.minute() as f32 / 60.0
}

/// A week view: blocks grow down from their start one after another; the now line steps with the clock.
#[component]
pub fn WeekView(props: WeekViewProps, cx: Scope<WeekViewEvent>) -> impl IntoElement {
    let span = move || if props.variant.get() == WeekViewVariant::Day { 1 } else { 7 };
    let first = move || props.start.with(|s| day(s)).unwrap_or_else(|| local_now().date());
    let all = computed(move || props.events.with(|e| bookings(e)));
    let range = move || {
        all.with(|b| {
            let shown: Vec<_> = b.iter().filter(|(_, b)| b.day < span()).collect();
            if shown.is_empty() {
                return HOURS;
            }
            let lo = shown.iter().map(|(_, b)| b.from.hour()).min().unwrap_or(HOURS.0);
            let hi = shown.iter().map(|(_, b)| b.to.hour() + u32::from(b.to.minute() > 0)).max().unwrap_or(HOURS.1);
            (lo.min(HOURS.0), hi.max(lo + 1).min(24))
        })
    };
    let now = signal(local_now());
    set_interval(Duration::from_millis(motion::TICK as u64), move || now.set(local_now()));
    let today = computed(move || now.get().date());
    let chosen = signal(None::<usize>);
    let weekday = move |date: NaiveDate| props.weekdays.with(|w| w.get(date.weekday().num_days_from_sunday() as usize).cloned().unwrap_or_default());
    let gutter = space::S8;
    let head = move |i: usize| {
        let date = first() + Days::new(i as u64);
        let today = date == today.get();
        view()
            .flex_1()
            .items_center()
            .py(space::S1)
            .border_l(stroke::HAIRLINE)
            .border_color(color::border)
            .child(typeset(text(weekday(date)), text::MICRO).uppercase().text_color(color::muted_foreground))
            .child(typeset(text(date.day().to_string()), text::LABEL).px(space::S1).rounded(radius::KEY).bg(if today { color::accent() } else { color::card() }).text_color(if today { color::accent_foreground() } else { color::foreground() }))
    };
    let block = move |i: usize, b: Booking, order: usize| {
        let (lo, _) = range();
        let top = (hours(b.from) - lo as f32) * HOUR.0;
        let tall = ((hours(b.to) - hours(b.from)) * HOUR.0).max(touch_height(size::CONTROL).0);
        let grow = animated_value(1.0);
        if !reduce_motion() {
            grow.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::SLOW).delay(motion::FAST * order as f32).easing(motion::OUT));
        }
        let on = move || chosen.get() == Some(i);
        let span_text = format!("{}–{}", b.from.format("%H:%M"), b.to.format("%H:%M"));
        state_transition(nsh_base::button())
            .accessibility_label(Some(SharedString::from(format!("{} {}", b.title, span_text))))
            .on_press(move || {
                chosen.set(Some(i));
                cx.emit(WeekViewEvent::Select(i as u32));
            })
            .absolute()
            .top(px(top))
            .left(space::S0)
            .right(space::S0)
            .h(px(tall))
            .mx(stroke::BORDER)
            .pl(space::S2)
            .pr(space::S1)
            .py(space::S1)
            .gap(space::S0)
            .overflow_hidden()
            .rounded(radius::KEY)
            .border(stroke::HAIRLINE)
            .border_color(color::foreground)
            .bg(move || if on() { color::primary() } else { color::card() })
            .origin_top()
            .bind_transform(TransformKind::ScaleY, &grow)
            .child(view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(stroke::BORDER).bg(color::accent))
            .child(typeset(text(span_text), text::MICRO).text_color(move || if on() { color::primary_foreground() } else { color::muted_foreground() }))
            .child(typeset(text(b.title), text::LABEL).uppercase().number_of_lines(1).text_color(move || if on() { color::primary_foreground() } else { color::foreground() }))
            .child(typeset(text(b.detail), text::BODY).number_of_lines(1).text_color(move || if on() { color::primary_foreground() } else { color::muted_foreground() }))
    };
    let line = animated_value(0.0);
    effect(move || {
        let (lo, _) = range();
        animate(&line, (hours(now.get().time()) - lo as f32) * HOUR.0, motion::BASE, motion::OUT);
    });
    let column = move |i: usize| {
        let (lo, hi) = range();
        let date = first() + Days::new(i as u64);
        let mut order = 0;
        let blocks: Vec<_> = all.with(|b| b.iter().filter(|(_, b)| b.day == i).cloned().collect());
        let today = date == today.get();
        view()
            .relative()
            .flex_1()
            .border_l(stroke::HAIRLINE)
            .border_color(color::border)
            .children((lo..hi).map(|_| view().h(HOUR).border_b(stroke::HAIRLINE).border_color(color::border)))
            .children(blocks.into_iter().map(|(at, b)| {
                order += 1;
                block(at, b, order - 1)
            }))
            .child(
                view()
                    .accessible(true)
                    .role(AccessibilityRole::Image)
                    .label(props.now)
                    .absolute()
                    .top(space::S0)
                    .left(space::S0)
                    .right(space::S0)
                    .h(stroke::BORDER)
                    .bg(color::accent)
                    .bind_transform(TransformKind::TranslateY, &line)
                    .style_when(move || !today || now.get().hour() < lo || now.get().hour() >= hi, |s| s.hidden())
                    .child(view().absolute().left(-space::S1).top(-space::S1).size(space::S2 + stroke::BORDER).rounded(radius::PILL).bg(color::accent)),
            )
    };
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .overflow_hidden()
        .child(
            scroll().horizontal().w_full().child(
                view()
                    .w_full()
                    .min_w(move || px(gutter.0 + DAY_LEAST * span() as f32))
                    .child(dynamic(move || view().flex_row().border_b(stroke::BORDER).border_color(color::foreground).child(view().w(gutter)).children((0..span()).map(head))))
                    .child(scroll().max_h(HOUR * 8.0).child(dynamic(move || {
                        let (lo, hi) = range();
                        view()
                            .flex_row()
                            .child(view().w(gutter).children((lo..hi).map(|h| typeset(text(format!("{h:02}:00")), text::MICRO).h(HOUR).px(space::S1).text_color(color::muted_foreground))))
                            .children((0..span()).map(column))
                    }))),
            ),
        )
}
