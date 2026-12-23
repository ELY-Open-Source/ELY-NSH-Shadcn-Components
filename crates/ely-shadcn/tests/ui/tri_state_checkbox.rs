//! 0044 TriStateCheckbox: a child makes the parent mixed; the parent checks every child, then clears them.

use ely_nsh_shadcn::{button, tri_state_checkbox};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(String::from("none"));
    view()
        .child(tri_state_checkbox().label("all").items(vec!["ch1".into(), "ch2".into(), "ch3".into()]).on_change(move |v: &Vec<String>| value.set(v.join(","))))
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn the_parent_follows_and_drives_its_children() {
    let (mut app, _) = start::<Probe>();
    app.press("label:ch2").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("value:ch2"));
    assert_eq!(app.screen().accessibility_state("label:all").unwrap().checked, Some(nsh_core::Checked::Mixed));
    app.press("label:all").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:ch1,ch2,ch3"), "{:?}", app.screen().texts());
    app.press("label:all").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:"));
}

#[component]
fn Swapped() -> impl IntoElement {
    let items = signal(vec![SharedString::from("a"), SharedString::from("b")]);
    view()
        .child(tri_state_checkbox().label("all").items(items).value(vec!["a".into(), "b".into()]))
        .child(button().label("swap").on_press(move || items.set(vec!["a".into(), "c".into()])))
}

#[test]
fn the_parent_counts_only_the_children_it_has() {
    let (mut app, _) = start::<Swapped>();
    assert_eq!(app.screen().accessibility_state("label:all").unwrap().checked, Some(nsh_core::Checked::True));
    app.press("label:swap").unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(app.screen().accessibility_state("label:all").unwrap().checked, Some(nsh_core::Checked::Mixed));
}
