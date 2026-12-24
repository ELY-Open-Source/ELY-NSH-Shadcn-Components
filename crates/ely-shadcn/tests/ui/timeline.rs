//! 0151 Timeline: a press opens an event's detail and reports it; the arrow keys go on from it; done, current and later events differ in their mark.

use ely_nsh_shadcn::{TimelineVariant, timeline};
use nsh_core::{ViewKind, platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let picked = signal(None::<u32>);
    view()
        .child(
            timeline()
                .label("shift")
                .events(vec!["boot".into(), "lock".into()])
                .times(vec!["09:00".into(), "2026-12-13".into()])
                .details(vec!["cold start".into(), "adat locked".into()])
                .now("now")
                .current(1)
                .on_select(move |i: &u32| picked.set(Some(*i))),
        )
        .child(text(move || format!("picked:{:?}", picked.get())))
}

#[test]
fn a_press_opens_and_reports() {
    let (mut app, _) = start::<Probe>();
    app.press("label:09:00 boot").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("picked:Some(0)") && app.shows("cold start"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().accessibility_state("label:09:00 boot").unwrap().expanded, Some(true));
    assert_eq!(app.screen().accessibility_description("label:09:00 boot").unwrap().as_deref(), Some("cold start"), "the open detail is not heard");
    assert!(app.screen().matches("label:2026-12-13 lock now").unwrap(), "the current event does not say so");
    app.press("label:09:00 boot").unwrap();
    assert!(app.settle());
    assert!(!app.shows("cold start"), "{:?}", app.screen().texts());
}

#[test]
fn the_arrow_keys_open_the_next_and_the_one_before() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("linux", |e| e.os = Os::Linux).unwrap();
    app.press_keys(&["tab", "down"]).unwrap();
    assert!(app.settle());
    assert!(app.shows("adat locked") && app.shows("picked:Some(1)"), "the keys start at the current event: {:?}", app.screen().texts());
    app.press_key("up").unwrap();
    assert!(app.settle());
    assert!(app.shows("cold start") && !app.shows("adat locked"), "{:?}", app.screen().texts());
}

#[component]
fn Marks() -> impl IntoElement {
    let at = signal(1_u32);
    view()
        .child(ely_nsh_shadcn::button().label("finish").on_press(move || at.set(3)))
        .child(timeline().label("plain").events(vec!["a".into(), "b".into(), "c".into()]).now("now").current(at).variant(TimelineVariant::Stacked))
}

/// The check marks on screen, the only drawings where no event has a detail.
fn checks(app: &nsh_testing::Headless) -> usize {
    app.screen().layout_nodes().iter().filter(|n| n.kind == ViewKind::Canvas && !n.hidden).count()
}

#[test]
fn only_what_is_done_is_checked_and_only_the_current_event_is_tagged() {
    let (mut app, _) = start::<Marks>();
    assert_eq!(checks(&app), 1);
    assert_eq!(app.screen().accessibility_state("label:a").unwrap().expanded, None, "an event without a detail says it opens");
    assert!(app.shows("now"), "{:?}", app.screen().texts());
    app.press("finish").unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(checks(&app), 3);
    assert!(!app.shows("now"), "{:?}", app.screen().texts());
}

#[component]
fn Shrinking() -> impl IntoElement {
    let short = signal(false);
    let picked = signal(None::<u32>);
    let events = move || if short.get() { vec![SharedString::from("a")] } else { vec!["a".into(), "b".into(), "c".into(), "d".into()] };
    view()
        .child(timeline().label("short").events(events).current(3_u32).on_select(move |i: &u32| {
            picked.set(Some(*i));
            short.set(true);
        }))
        .child(text(move || format!("picked:{:?}", picked.get())))
}

#[test]
fn the_keys_stay_among_the_events_left() {
    let (mut app, _) = start::<Shrinking>();
    app.press("label:d").unwrap();
    app.set_environment("linux", |e| e.os = Os::Linux).unwrap();
    app.press_keys(&["tab", "up"]).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("picked:Some(0)"), "{:?}", app.screen().texts());
}

#[component]
fn Nameless() -> impl IntoElement {
    let line = |label: &'static str, events: Vec<SharedString>, last: &'static str| timeline().label(label).events(events).times(vec!["09:00".into(), last.into()]);
    view().child(line("one", vec!["alone".into()], "")).child(line("blank", vec!["blank after".into(), " ".into()], "Thursday 2026-12-24")).child(line("short", vec!["none after".into()], "Thursday 2026-12-24"))
}

#[test]
fn a_time_without_an_event_takes_no_width() {
    let (app, _) = start::<Nameless>();
    let left = |of: &str| app.screen().layout(&format!("text:{of}")).unwrap().unwrap().bounds.origin.x;
    assert_eq!([left("blank after"), left("none after")], [left("alone"); 2]);
}
