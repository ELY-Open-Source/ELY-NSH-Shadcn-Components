//! 0202 TimePicker: the arrows step the pressed key; digits type into it.

use ely_nsh_shadcn::{TimePickerVariant, time_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(time_picker().label("start").value("09:30").on_change(move |v: &String| said.set(v.clone())))
        .child(time_picker().label("alarm").value("18:05").variant(TimePickerVariant::Period))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn arrows_step_and_digits_type() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("PM") && app.shows("06"), "{:?}", app.screen().texts());
    app.press("text:30").unwrap();
    app.press_key("up").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:09:31"), "{:?}", app.screen().texts());
    app.press("text:09").unwrap();
    app.press_key("1").unwrap();
    app.press_key("4").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:14:31"), "{:?}", app.screen().texts());
}
