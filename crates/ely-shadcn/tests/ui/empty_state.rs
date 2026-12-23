//! 0083 EmptyState: the key reports.

use ely_nsh_shadcn::empty_state;
use std::time::SystemTime;

use nsh_core::{prelude::*, time::Clock};

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    let armed = signal(false);
    view().child(empty_state().title("no takes").body("arm a channel").action("arm").on_action(move || armed.set(true))).child(text(move || format!("armed:{}", armed.get())))
}

#[test]
fn key_reports() {
    let (mut app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.press("arm").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("armed:true"), "{:?}", app.screen().texts());
}
