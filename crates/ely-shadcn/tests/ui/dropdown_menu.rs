//! 0170 DropdownMenu: the key opens the choices; choosing one reports it.

use ely_nsh_shadcn::{dropdown_menu};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(dropdown_menu().label("clock").trigger("source").items(vec!["internal".into(), "adat".into()]).checked("{item} on").on_change(move |i: &u32| got.set(*i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:source internal").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:adat").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:1"), "{:?}", app.screen().texts());
}
