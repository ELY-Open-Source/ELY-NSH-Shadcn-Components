//! 0209 TimezonePicker: a row chooses its zone; the box shows its offset and clock; the clear key empties it.

use ely_nsh_shadcn::timezone_picker;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(String::from("none"));
    let zones = [["utc", "+00:00"], ["tokyo", "+09:00"], ["delhi", "+05:30"]].iter().map(|z| z.iter().map(|f| SharedString::from(f.to_string())).collect()).collect::<Vec<Vec<_>>>();
    view()
        .child(timezone_picker().label("zone").zones(zones).placeholder("pick").clear("clear zone").on_change(move |v: &String| value.set(v.clone())))
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn a_row_chooses_and_the_clear_key_empties() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("pick"), "{:?}", app.screen().texts());
    app.press("label:zone").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("+05:30"), "{:?}", app.screen().texts());
    app.press("label:tokyo").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("value:tokyo") && app.shows("+09:00"), "{:?}", app.screen().texts());
    app.press("label:clear zone").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("value:") && app.shows("pick"), "{:?}", app.screen().texts());
}
