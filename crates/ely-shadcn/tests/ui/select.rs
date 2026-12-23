//! 0027 Select: the box opens the list, a row chooses its value, the clear button empties it; the focused row is highlighted.

use ely_nsh_shadcn::select;
use ely_nsh_shadcn::SelectItem;
use nsh_core::prelude::*;

use crate::{slop, start};

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(String::from("none"));
    view()
        .child(
            select()
                .label("output")
                .items(vec![SelectItem::new("a", "alpha"), SelectItem::new("b", "beta")])
                .placeholder("pick")
                .clear("clear output")
                .on_change(move |v: &String| value.set(v.clone())),
        )
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn a_row_chooses_and_the_clear_key_empties() {
    let (mut app, _) = start::<Probe>();
    app.press("label:output").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:beta").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:b"), "{:?}", app.screen().texts());
    assert!(app.shows("beta"));
    app.press("label:clear output").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:"), "{:?}", app.screen().texts());
    assert!(app.shows("pick"));
}

#[component]
fn Chosen() -> impl IntoElement {
    view().child(select().label("output").items(vec![SelectItem::new("a", "alpha"), SelectItem::new("b", "beta")]).value(Some(SharedString::from("b"))))
}

#[test]
fn the_focused_row_is_highlighted_until_the_focus_moves_on() {
    let (mut app, _) = start::<Chosen>();
    app.press("label:output").unwrap();
    assert!(app.settle());
    app.press_key("up").unwrap();
    assert!(app.settle());
    let row = format!("view:{}", app.screen().press_target("label:beta").unwrap().unwrap());
    let resting = app.screen().view_style(&row).unwrap().unwrap().background_color;
    app.press_key("down").unwrap();
    assert!(app.settle());
    assert_ne!(app.screen().view_style(&row).unwrap().unwrap().background_color, resting, "the focused row looks like the others");
    app.press_key("up").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().view_style(&row).unwrap().unwrap().background_color, resting, "a row stays highlighted after the focus left it");
}

#[test]
fn a_box_takes_no_touches_meant_for_what_is_around_it() {
    let (app, seen) = start::<Chosen>();
    assert_eq!(slop(&app, &seen, "label:output"), nsh_core::EdgeInsets::default());
}
