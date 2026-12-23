//! 0325 TapeCounter: the count reads with four wheels; reset zeroes it.

use ely_nsh_shadcn::tape_counter;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            tape_counter()
                .label("tc")
                .value(123)
                .labels(vec!["reset".into(), "tape {value}".into()])
                .on_reset(move || said.set("reset".into())),
        )
}

#[test]
fn reset_zeroes_the_count() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.screen().matches("label:tc tape 0123").unwrap());
    app.press("label:reset").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:reset"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:tc tape 0000").unwrap());
}
