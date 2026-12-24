//! 0162 GanttChart: the scale counts days, today is named and in view, a bar press reports its task and marks it.

use ely_nsh_shadcn::gantt_chart;
use nsh_core::prelude::*;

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
