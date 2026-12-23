//! 0068 Truncate: the key opens and closes it and its word follows.

use ely_nsh_shadcn::truncate;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let open = signal(false);
    view()
        .child(truncate().text("one two three four five six seven").lines(1).more("more").less("less").on_toggle(move |v: &bool| open.set(*v)))
        .child(text(move || format!("open:{}", open.get())))
}

#[test]
fn the_key_opens_and_closes() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("MORE"));
    app.press("label:more").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("open:true") && app.shows("LESS"), "{:?}", app.screen().texts());
    app.press("label:less").unwrap();
    assert!(app.settle());
    assert!(app.shows("open:false"), "{:?}", app.screen().texts());
}
