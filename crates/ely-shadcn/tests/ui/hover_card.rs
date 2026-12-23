//! 0187 HoverCard: a press on the name reports it.

use ely_nsh_shadcn::{hover_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view().child(hover_card().trigger("unit 04").title("preamp").values(vec!["+60".into()]).labels(vec!["gain".into()]).on_press(move || said.set("press".into()))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn it_works() {
    let (mut app, _) = start::<Probe>();
    app.press("label:unit 04").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:press"), "{:?}", app.screen().texts());
}
