//! 0121 Form: the keys report submit and reset; a failed submit's message shows.

use ely_nsh_shadcn::form;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let (sent, reset) = (signal(0), signal(0));
    view()
        .child(form().title("preset").submit("save").reset("reset").message("write failed").invalid(true).child(text("fields")).on_submit(move || sent.update(|n| *n += 1)).on_reset(move || reset.update(|n| *n += 1)))
        .child(text(move || format!("sent:{} reset:{}", sent.get(), reset.get())))
}

#[test]
fn keys_report_and_the_message_shows() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:preset").unwrap());
    assert!(app.shows("fields") && app.shows("write failed"), "{:?}", app.screen().texts());
    app.press("SAVE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("RESET").unwrap();
    assert!(app.settle());
    assert!(app.shows("sent:1 reset:1"), "{:?}", app.screen().texts());
}
