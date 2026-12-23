//! 0285 StatusBar: the message and readouts show; a pressed readout reports its index; readouts wider than the bar scroll into view; the filled look names its readouts in its text color.

use ely_nsh_shadcn::{StatusBarVariant, status_bar};
use nsh_core::prelude::*;

use crate::{start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            status_bar()
                .label("status")
                .items(vec!["mode".into(), "sync".into()])
                .values(vec!["precision".into(), "locked".into()])
                .message("slot saved")
                .on_select(move |i: &u32| said.set(format!("select {i}"))),
        )
}

#[test]
fn readouts_report_their_index() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("slot saved"), "{:?}", app.screen().texts());
    assert!(app.shows("locked"), "{:?}", app.screen().texts());
    app.press("label:sync locked").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:select 1"), "{:?}", app.screen().texts());
}

#[component]
fn Primary() -> impl IntoElement {
    status_bar().label("filled").items(vec!["mode".into()]).values(vec!["precision".into()]).variant(StatusBarVariant::Primary)
}

#[test]
fn the_filled_bar_names_readouts_in_its_text_color() {
    let app = start_desktop::<Primary>();
    let screen = app.screen();
    let name = screen.span_style("text:/^mode$/i").unwrap_or_else(|e| panic!("{e}: {:?}", screen.texts()));
    let value = screen.span_style("text:/^precision$/i").unwrap_or_else(|e| panic!("{e}: {:?}", screen.texts()));
    assert_eq!(name.color, value.color, "the readout name is drawn in another color than its value");
}

#[component]
fn Crowded() -> impl IntoElement {
    let words = |s: &str| s.split(' ').map(|w| SharedString::from(w.to_string())).collect::<Vec<_>>();
    status_bar().label("crowded").items(words("a b c d e f g h")).values(words("alpha bravo charlie delta echo foxtrot golf hotel"))
}

#[test]
fn readouts_wider_than_the_bar_scroll_into_view() {
    let (mut app, _) = start::<Crowded>();
    let clipped = |app: &nsh_testing::Headless| app.screen().layout("text:hotel").unwrap().expect("the last readout shows").clipped;
    assert!(clipped(&app), "the readouts fit the bar: the test needs them wider");
    app.scroll("text:hotel", px(400.0)).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!clipped(&app), "the last readout stays cut off");
}

#[component]
fn Live() -> impl IntoElement {
    let step = signal(0_u32);
    view()
        .child(ely_nsh_shadcn::button().label("next").on_press(move || step.update(|s| *s += 1)))
        .child(status_bar().label("live").values(move || vec![format!("{} errors", step.get()).into()]).message(move || format!("step {}", step.get())))
}

#[test]
fn messages_and_values_that_change_take_the_place_of_the_old_and_names_are_optional() {
    let (mut app, _) = start::<Live>();
    assert!(app.shows("step 0") && app.screen().matches("label:0 errors").unwrap(), "{:?}", app.screen().texts());
    app.press("next").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("step 1") && app.shows("1 errors") && !app.shows("step 0"), "{:?}", app.screen().texts());
}
