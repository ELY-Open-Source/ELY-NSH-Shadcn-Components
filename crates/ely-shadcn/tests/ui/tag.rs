//! 0074 Tag: the remove button reports once, after the tag faded; a disabled tag stays; another name in its place shows again.

use ely_nsh_shadcn::tag;
use nsh_core::prelude::*;

use crate::{start, touch_target};

#[component]
fn Probe() -> impl IntoElement {
    let removed = signal(0);
    view()
        .p(px(40.0))
        .child(tag().label("xlr").remove("remove {label}").on_remove(move || removed.update(|n| *n += 1)))
        .child(tag().label("fixed").remove("remove {label}").disabled(true))
        .child(tag().label("plain"))
        .child(text(move || format!("removed:{}", removed.get())))
}

#[test]
fn remove_key_reports() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("xlr"), "{:?}", app.screen().texts());
    app.press("label:remove xlr").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("removed:1"), "{:?}", app.screen().texts());
}

#[test]
fn a_second_press_while_it_goes_reports_nothing_more() {
    let (mut app, _) = start::<Probe>();
    app.press("label:remove xlr").unwrap();
    app.press("label:remove xlr").unwrap();
    app.wait(std::time::Duration::from_millis(400)).unwrap();
    assert!(app.shows("removed:1"), "{:?}", app.screen().texts());
}

#[test]
fn only_a_tag_that_can_go_has_a_button() {
    let (app, seen) = start::<Probe>();
    assert!(!app.screen().enabled("label:remove fixed").unwrap());
    assert_eq!(app.screen().count("role:button"), Ok(2));
    let target = touch_target(&app, &seen, "label:remove xlr");
    assert!(target.width.0 >= 44.0 && target.height.0 >= 44.0, "{target:?}");
}

#[component]
fn Reused() -> impl IntoElement {
    let name = signal(SharedString::from("first"));
    let count = signal(0);
    view()
        .p(px(40.0))
        .child(tag().label(name).remove("remove {label}").on_remove(move || {
            count.update(|n| *n += 1);
            name.set("second".into());
        }))
        .child(text(move || format!("removed:{}", count.get())))
}

#[test]
fn another_name_in_its_place_can_be_removed_too() {
    let (mut app, _) = start::<Reused>();
    app.press("label:remove first").unwrap();
    app.wait(std::time::Duration::from_millis(400)).unwrap();
    app.press("label:remove second").unwrap();
    app.wait(std::time::Duration::from_millis(400)).unwrap();
    assert!(app.shows("removed:2"), "{:?}", app.screen().texts());
}
