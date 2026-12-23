//! 0206 WeekView: seven days side by side on a grid of hours, each event a block at its time, a line at the present time.

use chrono::{Datelike, Days, NaiveDate, NaiveTime, Timelike};
use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        calendar::{clock, day, figures},
        look::ringed,
        text::{measure, typeset},
        time_picker::time,
    },
    tokens::{TypeStyle, color, motion, opacity, radius, shadow, size, space, stroke, text},
};

/// The look of a [`WeekView`]; `week` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum WeekViewVariant {
    /// Seven days from `start`.
    #[default]
    Week,
    /// Alias 0207 DayView: the one day of `start`.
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
    /// Each event: its day from `start` (`0` to `6`), from and to (`09:00`), title, detail, and the chart color it is drawn in (`1` to `5`; left out, `1`).
    #[prop(default)]
    pub events: Prop<Vec<Vec<SharedString>>>,
    /// The seven weekday names, Sunday first.
    #[prop(default)]
    pub weekdays: Prop<Vec<SharedString>>,
    /// What screen readers call the line at the present time.
    #[prop(default)]
    pub now: Prop<SharedString>,
    /// How many days it shows.
    #[prop(default)]
    pub variant: Prop<WeekViewVariant>,
}

/// What a [`WeekView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WeekViewEvent {
    /// An event was pressed: its index in `events`.
    #[args(index)]
    Select(u32),
}

/// The hours shown at least, and how many show before the grid scrolls; the last one is cut, so that the day is seen to go on.
const HOURS: (u32, u32) = (8, 18);
const SHOWN: f32 = 8.5;
/// The hours of a day.
const DAY: f32 = 24.0;
/// The room beside a block's words: its bar, its padding and the rim that parts it from its neighbors.
const CHROME: f32 = stroke::LINE.0 + space::S1_5.0 * 2.0 + stroke::BORDER.0 * 2.0;
/// The type of a block's title and of its other lines.
const TITLE: TypeStyle = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };

/// The height of an hour.
fn hour() -> Points {
    if is_desktop() { space::S12 } else { space::S16 }
}

/// The chart color named by `series`, `1` to `5`; the first for anything else.
pub(crate) fn series(series: &str) -> fn() -> AdaptiveColor {
    match series.trim() {
        "2" => color::chart_2,
        "3" => color::chart_3,
        "4" => color::chart_4,
        "5" => color::chart_5,
        _ => color::chart_1,
    }
}

/// A day's part of an event read from its fields: the hours from midnight it runs between.
#[derive(Clone, PartialEq)]
struct Entry {
    at: usize,
    day: usize,
    from: NaiveTime,
    to: NaiveTime,
    start: f32,
    end: f32,
    title: SharedString,
    detail: SharedString,
    series: SharedString,
}

/// An event with its place: its top and height, and its lane among those beside it.
#[derive(Clone, PartialEq)]
struct Block {
    entry: Entry,
    top: f32,
    tall: f32,
    lane: usize,
    lanes: usize,
}

/// The events with readable fields, one that ends before it starts in two parts, the second on the next day; a malformed one is logged and left out.
fn entries(events: &[Vec<SharedString>]) -> Vec<Entry> {
    events
        .iter()
        .enumerate()
        .flat_map(|(at, e)| {
            let field = |i: usize| e.get(i).cloned().unwrap_or_default();
            let entry = (|| {
                let (from, to) = (time(&field(1))?, time(&field(2))?);
                let end = if to < from { DAY } else { hours(to) };
                Some(Entry { at, day: figures(field(0).trim(), 1)? as usize, from, to, start: hours(from), end, title: field(3), detail: field(4), series: field(5) })
            })();
            if entry.is_none() {
                log::error!("week view: event {at} needs a day, HH:MM from and to: {e:?}");
            }
            let rest = entry.clone().filter(|e| e.to < e.from && hours(e.to) > 0.0).map(|e| Entry { day: e.day.saturating_add(1), start: 0.0, end: hours(e.to), ..e });
            entry.into_iter().chain(rest)
        })
        .collect()
}

/// A time as hours from midnight.
fn hours(t: NaiveTime) -> f32 {
    t.hour() as f32 + t.minute() as f32 / 60.0
}

/// `day`'s events between the hours `first` and `last`, `hour` tall each and `least` at least, those that meet side by side in lanes.
fn blocks(entries: &[Entry], day: usize, (first, last): (u32, u32), hour: f32, least: f32) -> Vec<Block> {
    let mut all: Vec<Block> = entries
        .iter()
        .filter(|e| e.day == day)
        .map(|e| Block { top: ((e.start - first as f32) * hour).min((last - first) as f32 * hour - least), tall: ((e.end - e.start) * hour).max(least), entry: e.clone(), lane: 0, lanes: 1 })
        .collect();
    all.sort_by(|a, b| a.top.total_cmp(&b.top).then(b.tall.total_cmp(&a.tall)));
    let (mut start, mut end, mut ends) = (0, 0.0_f32, Vec::<f32>::new());
    for i in 0..=all.len() {
        // A block below every one of the group before it ends that group.
        if i == all.len() || all[i].top >= end {
            for block in &mut all[start..i] {
                block.lanes = ends.len();
            }
            (start, ends) = (i, Vec::new());
        }
        let Some(block) = all.get_mut(i) else { break };
        let bottom = block.top + block.tall;
        block.lane = ends.iter().position(|e| *e <= block.top).unwrap_or(ends.len());
        match ends.get_mut(block.lane) {
            Some(lane) => *lane = bottom,
            None => ends.push(bottom),
        }
        end = end.max(bottom);
    }
    all
}

/// A schedule: the line at the present time moves with the clock.
#[component]
pub fn WeekView(props: WeekViewProps, cx: Scope<WeekViewEvent>) -> impl IntoElement {
    let span = move || if props.variant.get() == WeekViewVariant::Day { 1 } else { 7 };
    let now = clock();
    let today = computed(move || now.get().date());
    let first = move || props.start.with(|s| day(s)).unwrap_or_else(|| today.get());
    let all = computed(move || props.events.with(|e| entries(e)));
    let range = computed(move || {
        all.with(|all| {
            let shown = || all.iter().filter(|e| e.day < span());
            let last = shown().map(|e| e.end.ceil() as u32).max().unwrap_or(HOURS.1);
            let first = shown().map(|e| e.start as u32).min().unwrap_or(HOURS.0);
            (first.min(HOURS.0), last.max(HOURS.1))
        })
    });
    let places = computed(move || {
        let least = touch_height(space::S6).0;
        all.with(|all| (0..span()).map(|i| blocks(all, i, range.get(), hour().0, least)).collect::<Vec<_>>())
    });
    // Days wider than their frame scroll sideways; on touch screens each of the events that meet in one is wide enough for a finger and a word.
    let day_least = move || {
        let lanes = places.with(|p| p.iter().flatten().map(|b| b.lanes).max().unwrap_or(1));
        if is_desktop() { space::S16 + space::S6 } else { (space::S16 * lanes as f32).max(space::S16 + space::S8) + stroke::BORDER }
    };
    let wide = signal(0.0_f32);
    let chosen = signal(None::<usize>);
    let gutter = space::S12;
    let head = move |i: usize| {
        let date = first() + Days::new(i as u64);
        let weekday = move |date: NaiveDate| props.weekdays.with(|w| w.get(date.weekday().num_days_from_sunday() as usize).cloned().unwrap_or_default());
        let here = date == today.get();
        view()
            .flex_1()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(space::S1)
            .h(size::CONTROL_LARGE)
            .child(Some(weekday(date)).filter(|w| !w.is_empty()).map(|w| typeset(text(w), text::CAPTION).text_color(color::muted_foreground)))
            .child(
                view()
                    .min_w(space::S6)
                    .h(space::S6)
                    .items_center()
                    .justify_center()
                    .rounded(radius::FULL)
                    .when(here, |v| v.bg(color::primary))
                    .child(typeset(text(date.day().to_string()), text::LABEL).tabular_nums().text_color(if here { color::primary_foreground } else { color::foreground })),
            )
    };
    let block = move |b: Block| {
        let (at, tint) = (b.entry.at, series(&b.entry.series));
        let on = move || chosen.get() == Some(at);
        let times = format!("{}–{}", b.entry.from.format("%H:%M"), b.entry.to.format("%H:%M"));
        let line = text::CAPTION.line_height.0;
        // A title, then its time and its detail as far as whole lines fit.
        let room = ((b.tall - space::S1.0 * 2.0) / line).floor() as usize;
        let row = |words: SharedString, tone: fn() -> AdaptiveColor, style: TypeStyle| typeset(text(words).number_of_lines(1), style).text_color(tone);
        let need = (measure(&times, text::CAPTION) + CHROME) * b.lanes as f32;
        let roomy = computed(move || wide.get() <= 0.0 || (wide.get() - gutter.0) / span() as f32 - stroke::BORDER.0 >= need);
        let button = nsh_base::button()
            .accessibility_label(Some(SharedString::from(format!("{} {}", b.entry.title, times))))
            .accessibility_hint(Some(b.entry.detail.clone()).filter(|d| !d.is_empty()))
            .selected(move || on())
            .on_press(move || {
                chosen.set(Some(at));
                cx.emit(WeekViewEvent::Select(at as u32));
            })
            .absolute()
            .top(px(b.top))
            .left(relative(b.lane as f32 / b.lanes as f32))
            .w(relative(1.0 / b.lanes as f32))
            .h(px(b.tall))
            .p(stroke::BORDER)
            .group()
            .child(
                state_transition(view())
                    .flex_1()
                    .flex_row()
                    .rounded(radius::SM)
                    .overflow_hidden()
                    .bg(color::card)
                    .group_focus_visible(ringed)
                    .style_when(on, move |s| s.inset_ring(stroke::BORDER).inset_ring_color(tint))
                    .child(view().w(stroke::LINE).bg(tint))
                    .child(
                        state_transition(view())
                            .flex_1()
                            .px(space::S1_5)
                            .py(space::S1 - stroke::BORDER)
                            .when(room < 2, |v| v.justify_center().py(space::S0))
                            .bg(move || tint().opacity(if on() { opacity::ERROR_RING } else { opacity::TINT }))
                            .group_hover(move |s| s.bg(move || tint().opacity(opacity::ERROR_RING)))
                            .child(row(b.entry.title.clone(), color::foreground, TITLE))
                            .child(dynamic(move || (room >= 2 && roomy.get()).then(|| row(SharedString::from(times.clone()), color::muted_foreground, text::CAPTION).tabular_nums())))
                            .child((room >= 3 && !b.entry.detail.is_empty()).then(|| row(b.entry.detail.clone(), color::muted_foreground, text::CAPTION))),
                    ),
            );
        button.style_when(on, |s| s.z_index(1))
    };
    let line = animated_value(0.0);
    effect(move || animate(&line, (hours(now.get().time()) - range.get().0 as f32) * hour().0, motion::BASE, motion::OUT));
    let column = move |i: usize| {
        let (lo, hi) = range.get();
        let here = first() + Days::new(i as u64) == today.get();
        let here_blocks = places.with(|p| p.get(i).cloned().unwrap_or_default());
        let present = view()
            .accessible(move || !props.now.with(|n| n.is_empty()))
            .role(move || if props.now.with(|n| n.is_empty()) { AccessibilityRole::None } else { AccessibilityRole::Image })
            .label(props.now)
            .absolute()
            .top(space::S0)
            .left(space::S0)
            .right(space::S0)
            .h(stroke::BORDER)
            .z_index(2)
            .pointer_events(PointerEvents::None)
            .bg(color::primary)
            .bind_transform(TransformKind::TranslateY, &line)
            .style_when(move || !here || !(lo..hi).contains(&now.get().hour()), |s| s.hidden())
            .child(view().absolute().left(-space::S1).top((stroke::BORDER - space::S2) / 2.0).size(space::S2).rounded(radius::FULL).bg(color::primary));
        view()
            .relative()
            .flex_1()
            .border_l(stroke::BORDER)
            .border_color(color::border)
            .children((lo..hi).map(|h| view().h(hour()).when(h > lo, |v| v.border_t(stroke::BORDER).border_color(color::border))))
            .children(here_blocks.into_iter().map(block))
            .child(present)
    };
    let scale = move |h: u32| {
        let first = h == range.get().0;
        view().h(hour()).items_end().pr(space::S2).child((!first).then(|| typeset(text(format!("{h:02}:00")), text::CAPTION).mt(-(text::CAPTION.line_height / 2.0)).tabular_nums().text_color(color::muted_foreground)))
    };
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(color::card)
        .shadow(shadow::SM)
        .overflow_hidden()
        .child(
            scroll().horizontal().w_full().child(
                view()
                    .w_full()
                    .min_w(move || gutter + day_least() * span() as f32)
                    .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
                    .child(dynamic(move || view().flex_row().border_b(stroke::BORDER).border_color(color::border).child(view().w(gutter)).children((0..span()).map(head))))
                    .child(scroll().max_h(hour() * SHOWN).child(dynamic(move || {
                        let (lo, hi) = range.get();
                        view().flex_row().child(view().w(gutter).children((lo..hi).map(scale))).children((0..span()).map(column))
                    }))),
            ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lanes(events: &[(&str, &str)]) -> Vec<(usize, usize, usize)> {
        let rows: Vec<Vec<SharedString>> = events.iter().map(|(from, to)| ["0", from, to, "x", ""].iter().map(|f| SharedString::from(f.to_string())).collect()).collect();
        blocks(&entries(&rows), 0, (8, 18), 48.0, 24.0).into_iter().map(|b| (b.entry.at, b.lane, b.lanes)).collect()
    }

    #[test]
    fn events_that_meet_stand_side_by_side() {
        assert_eq!(lanes(&[("09:00", "11:00"), ("10:00", "12:00"), ("11:00", "12:00"), ("13:00", "14:00")]), [(0, 0, 2), (1, 1, 2), (2, 0, 2), (3, 0, 1)]);
    }

    #[test]
    fn events_one_after_another_take_the_whole_day() {
        assert_eq!(lanes(&[("10:00", "11:00"), ("09:00", "10:00")]), [(1, 0, 1), (0, 0, 1)]);
    }

    #[test]
    fn every_event_stands_within_the_hours_shown() {
        for from in (0..24 * 60).step_by(7) {
            for to in (0..24 * 60).step_by(11) {
                let time = |m: i32| SharedString::from(format!("{:02}:{:02}", m / 60, m % 60));
                let all = entries(&[vec!["0".into(), time(from), time(to), "x".into()]]);
                let hours = ((from / 60) as u32, (all[0].end.ceil() as u32).max((from / 60) as u32 + 1));
                let block = &blocks(&all, 0, hours, 48.0, 24.0)[0];
                let bottom = (hours.1 - hours.0) as f32 * 48.0;
                assert!(block.top >= 0.0 && block.top + block.tall <= bottom + 0.1, "{from} to {to}: {} + {} in {bottom}", block.top, block.tall);
            }
        }
    }

    #[test]
    fn an_event_shorter_than_a_line_does_not_cover_the_next() {
        assert_eq!(lanes(&[("09:00", "09:05"), ("09:05", "10:00")]), [(0, 0, 2), (1, 1, 2)]);
    }

    #[test]
    fn a_night_goes_on_the_next_day() {
        let rows: Vec<Vec<SharedString>> = [["0", "22:00", "01:00"], ["1", "00:30", "02:00"], ["2", "22:00", "00:00"]].iter().map(|e| e.map(SharedString::from).to_vec()).collect();
        let day = |day| blocks(&entries(&rows), day, (0, 24), 48.0, 24.0).into_iter().map(|b| (b.entry.at, b.top, b.tall, b.lanes)).collect::<Vec<_>>();
        assert_eq!(day(0), [(0, 22.0 * 48.0, 96.0, 1)]);
        assert_eq!(day(1), [(0, 0.0, 48.0, 2), (1, 24.0, 72.0, 2)]);
        assert_eq!(day(2), [(2, 22.0 * 48.0, 96.0, 1)]);
        assert_eq!(day(3), []);
    }

    #[test]
    fn a_day_is_one_digit() {
        for odd in ["+1", "01", "-1", "", "18446744073709551615"] {
            assert!(entries(&[[odd, "09:00", "10:00"].map(|f| SharedString::from(f.to_string())).to_vec()]).is_empty(), "{odd:?}");
        }
    }
}
