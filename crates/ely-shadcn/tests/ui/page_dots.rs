//! 0119 PageDots: a press on a dot reports its index; screen readers hear each dot by its label and the current one selected.

use ely_nsh_shadcn::page_dots;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let at = signal(0_u32);
    view().child(page_dots().total(4).value(at).label("modules").item_label("module {n} of {total}").on_change(move |i: &u32| at.set(*i))).child(text(move || format!("at:{}", at.get())))
}

#[test]
fn press_picks_a_dot() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:modules").unwrap());
    app.press("label:module 3 of 4").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("at:2"), "{:?}", app.screen().texts());
    assert!(app.screen().accessibility_state("label:module 3 of 4").unwrap().selected);
}
