//! 0109 Card: the action button reports.

use ely_nsh_shadcn::card;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let done = signal(false);
    view().child(card().title("clock").body("tcxo").meta("48 khz").action("calibrate").on_action(move || done.set(true))).child(text(move || format!("done:{}", done.get())))
}

#[test]
fn action_reports() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("clock") && app.shows("48 khz"), "{:?}", app.screen().texts());
    app.press("calibrate").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("done:true"), "{:?}", app.screen().texts());
}
