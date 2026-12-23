//! 0318 DotMatrixDisplay: a press steps to the next message.

use ely_nsh_shadcn::dot_matrix_display;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            dot_matrix_display()
                .label("board")
                .messages(vec!["ONE".into(), "TWO".into()])
                .on_change(move |i: &u32| said.set(format!("change {i}"))),
        )
}

#[test]
fn press_steps_the_message() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.press("label:board: ONE").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 1"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:board: TWO").unwrap());
}
