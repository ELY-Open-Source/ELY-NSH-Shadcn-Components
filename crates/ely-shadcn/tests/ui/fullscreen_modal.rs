//! 0189 FullscreenModal: the action key and the close key report.

use ely_nsh_shadcn::{fullscreen_modal};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view().child(fullscreen_modal().open(true).title("preset").close("close editor").action("save").on_action(move || said.set("action".into())).on_close(move || said.set("close".into())).child(text("gains"))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn it_works() {
    let (mut app, _) = start::<Probe>();
    app.press("save").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:action"), "{:?}", app.screen().texts());
    app.press("label:close editor").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:close"), "{:?}", app.screen().texts());
}
