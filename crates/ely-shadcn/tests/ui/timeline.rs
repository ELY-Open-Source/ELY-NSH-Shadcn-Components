//! 0151 Timeline: a press opens an event's detail and reports it.

use ely_nsh_shadcn::timeline;
use nsh_core::prelude::*;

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
}
