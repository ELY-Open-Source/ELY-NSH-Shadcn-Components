//! 0010 LoadingButton: presses report until it loads; while loading it takes none and screen readers hear it busy.

use ely_nsh_shadcn::loading_button;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let presses = signal(0);
    view()
        .child(loading_button().label("submit").loading(move || presses.get() > 0).on_press(move || presses.update(|n| *n += 1)))
        .child(text(move || format!("presses:{}", presses.get())))
}

#[test]
fn it_takes_no_presses_while_loading() {
    let (mut app, _) = start::<Probe>();
    app.press("submit").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("presses:1"));
    assert!(!app.screen().enabled("submit").unwrap());
    assert!(app.screen().accessibility_state("label:submit").unwrap().busy);
}
