//! 0183 Drawer: the close key asks it to close.

use ely_nsh_shadcn::{drawer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view().child(drawer().open(true).title("inspector").close("close inspector").on_close(move || said.set("close".into())).child(text("gain row"))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn it_works() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("gain row"), "{:?}", app.screen().texts());
    app.press("label:close inspector").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:close"), "{:?}", app.screen().texts());
}
