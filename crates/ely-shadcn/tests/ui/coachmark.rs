//! 0194 Coachmark: the bubble shows at once; its key acknowledges it.

use ely_nsh_shadcn::{coachmark};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view().child(coachmark().target("pad").title("attenuator").body("use on hot sources").dismiss("got it").on_dismiss(move || said.set("dismiss".into()))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn it_works() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("use on hot sources"), "{:?}", app.screen().texts());
    app.press("GOT IT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:dismiss"), "{:?}", app.screen().texts());
}
