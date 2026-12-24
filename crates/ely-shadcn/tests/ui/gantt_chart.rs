//! 0162 GanttChart: the scale counts days, today is named and in view, a bar press reports its task and marks it.

use std::sync::{Mutex, PoisonError};

use ely_nsh_shadcn::gantt_chart;
use nsh_core::{MountItem, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let picked = signal(None::<u32>);
    view()
        .child(
            gantt_chart()
                .label("build")
                .tasks(vec!["layout".into(), "mill".into()])
                .starts(vec![1, 4])
                .durations(vec![4, 6])
                .today(5)
                .marks(vec!["today".into(), "day {n}".into()])
                .bar("{task}, day {start} to {end}")
                .on_select(move |i: &u32| picked.set(Some(*i))),
        )
        .child(text(move || format!("picked:{:?}", picked.get())))
}

#[test]
fn bars_report_and_the_scale_counts() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("day 1") && app.shows("day 6") && app.shows("today"), "{:?}", app.screen().texts());
    app.press("label:mill, day 4 to 9").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("picked:Some(1)"), "{:?}", app.screen().texts());
    assert!(app.screen().selected("label:mill, day 4 to 9").unwrap() && !app.screen().selected("label:layout, day 1 to 4").unwrap());
}

#[component]
fn Edges() -> impl IntoElement {
    view()
        .child(gantt_chart().label("bare").tasks(vec!["one day".into()]).starts(vec![0]).durations(vec![0]).marks(vec!["today".into(), "day {n}".into()]).bar("{task} {start}-{end}"))
        .child(gantt_chart().label("under").tasks(vec!["plan".into()]).today(6).marks(vec!["now".into(), "d{n}".into()]))
        .child(gantt_chart().label("none"))
}

#[test]
fn a_task_lasts_a_day_at_least_and_today_takes_the_place_of_its_number() {
    let (app, _) = start::<Edges>();
    assert!(app.screen().matches("label:one day 1-1").unwrap(), "{:?}", app.screen().texts());
    assert!(!app.shows("today"), "no today draws none: {:?}", app.screen().texts());
    assert!(app.shows("now") && app.shows("d1") && !app.shows("d6"), "{:?}", app.screen().texts());
}

#[component]
fn Todays() -> impl IntoElement {
    let plan = |today: u32| gantt_chart().label("plan").tasks(vec!["a".into()]).durations(vec![24]).today(today).marks(vec!["now".into(), "day {n}".into()]);
    view().children((6..18).map(plan))
}

#[test]
fn it_opens_with_today_in_view_and_no_day_cut_at_the_left() {
    let (app, _) = start::<Todays>();
    let nodes = app.screen().layout_nodes();
    let spans = |b: &Bounds<Points>| ((b.origin.x.0, b.origin.x.0 + b.size.width.0), (b.origin.y.0, b.origin.y.0 + b.size.height.0));
    let charts: Vec<_> = nodes.iter().filter(|n| n.scroll.as_ref().is_some_and(|s| s.horizontal)).map(|n| spans(&n.bounds)).collect();
    assert_eq!(charts.len(), 12);
    for ((left, right), (top, bottom)) in charts {
        for (words, bounds) in nodes.iter().filter_map(|n| n.text.as_ref().map(|t| (t.text.text.to_string(), n.bounds))) {
            let ((from, to), (y, _)) = spans(&bounds);
            if y < top || y >= bottom {
                continue;
            }
            assert!(words != "now" || from >= left && to <= right, "today stands at {from} to {to}, outside {left} to {right}");
            assert!(!words.starts_with("day") || to <= left || from >= left, "{words} is cut: {from} to {to}, from {left}");
        }
    }
}

#[component]
fn Braces() -> impl IntoElement {
    gantt_chart().label("plan").tasks(vec!["{start} {end}".into()]).starts(vec![2]).durations(vec![3]).bar("{task}: {start}-{end}")
}

#[test]
fn a_task_named_like_a_placeholder_keeps_its_name() {
    let (app, _) = start::<Braces>();
    assert!(app.screen().matches("label:{start} {end}: 2-4").unwrap(), "{:?}", app.screen().texts());
}

#[component]
fn Endless() -> impl IntoElement {
    gantt_chart().label("late").tasks(vec!["a".into()]).starts(vec![3]).durations(vec![4]).today(2).bar("{task}")
}

#[test]
fn a_today_without_a_word_has_no_empty_pill() {
    let (app, _) = start::<Endless>();
    assert!(!app.screen().layout_nodes().iter().any(|n| n.text.as_ref().is_some_and(|t| t.text.text.is_empty() && n.bounds.size.width.0 > 0.0)));
}

/// How long the one task of [`Span`] lasts, and its today; the engine renders on a thread of its own.
static SPAN: Mutex<(u32, u32)> = Mutex::new((1, 0));

/// Held by a test while it sets [`SPAN`].
static TURN: Mutex<()> = Mutex::new(());

#[component]
fn Span() -> impl IntoElement {
    let (days, today) = *SPAN.lock().unwrap();
    gantt_chart().label("plan").tasks(vec!["a".into()]).durations(vec![days]).today(today).marks(vec!["now".into(), "d{n}".into()]).bar("bar")
}

fn spanning(days: u32, today: u32) -> (nsh_testing::Headless, crate::Seen) {
    *SPAN.lock().unwrap() = (days, today);
    start::<Span>()
}

/// Fails unless each fifth day in view has its number where the day is.
fn numbered(app: &nsh_testing::Headless, days: u32, today: u32) {
    let nodes = app.screen().layout_nodes();
    let port = nodes.iter().find(|n| n.scroll.is_some()).unwrap().bounds;
    let (left, right) = (port.origin.x.0, port.origin.x.0 + port.size.width.0);
    let zero = app.screen().layout("label:bar").unwrap().unwrap().bounds.origin.x.0;
    let first = ((left - zero) / 32.0).max(0.0) as u32 + 1;
    let seen = (first..=days).take_while(|d| zero + 32.0 * (*d as f32) <= right).filter(|d| d % 5 == 1 && *d != today).collect::<Vec<_>>();
    assert!(!seen.is_empty(), "no numbered day is in view");
    for day in seen {
        let at = nodes.iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text == format!("d{day}"))).unwrap_or_else(|| panic!("day {day} of {days} is not there"));
        let from = zero + 32.0 * (day - 1) as f32;
        assert!((from..from + 32.0).contains(&at.bounds.origin.x.0), "day {day} of {days} stands at {:?}, not in {from}..", at.bounds.origin.x);
    }
}

#[test]
fn a_long_span_has_no_more_views_than_a_short_one() {
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let views = |days, today| spanning(days, today).1.lock().unwrap().iter().filter(|i| matches!(i, MountItem::Create { .. })).count();
    // The todays stand alike among the numbers and the parts of the scale.
    assert_eq!(views(1000, 500), views(3000, 500 + 5 * 64 * 3));
}

#[test]
fn the_longest_span_there_is_opens() {
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    for today in [0, 1, u32::MAX] {
        let (app, _) = spanning(u32::MAX, today);
        assert!(app.screen().matches("label:bar").unwrap(), "{today}");
    }
}

#[test]
fn every_day_scrolled_to_is_on_the_scale() {
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    for (days, today) in [(1, 0), (40, 7), (200, 0), (900, 0), (900, 450), (900, 900)] {
        let (mut app, _) = spanning(days, today);
        numbered(&app, days, today);
        for by in [700.0, 3000.0, 9000.0, 30000.0, -2100.0, -9000.0, -30000.0] {
            app.wheel("label:bar", Point::new(px(by), px(0.0))).unwrap();
            assert!(app.settle(), "the app never settled");
            numbered(&app, days, today);
        }
    }
}
