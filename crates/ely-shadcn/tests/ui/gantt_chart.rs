//! 0162 GanttChart: the scale counts days, today is tagged, a bar press reports its task.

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
}
