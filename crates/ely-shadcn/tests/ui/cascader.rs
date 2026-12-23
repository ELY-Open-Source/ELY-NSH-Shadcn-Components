//! 0036 Cascader: each branch opens the next column; a leaf chooses the path and shows it in the box; a way back on phones; the open branch looks open under the pointer.

use ely_nsh_shadcn::cascader;
use ely_nsh_shadcn::TreeItem;
use nsh_core::prelude::*;

use crate::{start, start_desktop};

fn sites() -> Vec<TreeItem> {
    let rack = TreeItem::new("n/a1", "a1").children([TreeItem::new("n/a1/u1", "u1"), TreeItem::new("n/a1/u2", "u2")]);
    vec![TreeItem::new("n", "north").child(rack), TreeItem::new("s", "south"), TreeItem::new("w", "west").disabled(true)]
}

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(String::from("none"));
    view()
        .child(cascader().label("unit").items(sites()).placeholder("pick").separator(" / ").back("up").on_change(move |v: &Vec<String>| value.set(v.join(","))))
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn branches_open_columns_and_a_leaf_chooses() {
    let (mut app, _) = start::<Probe>();
    app.press("label:unit").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.press("label:west").is_err(), "a disabled item takes a press");
    app.press("label:north").unwrap();
    assert!(app.settle());
    app.press("label:a1").unwrap();
    assert!(app.settle());
    app.press("label:u2").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:n,n/a1,n/a1/u2"), "{:?}", app.screen().texts());
    assert!(app.shows("north / a1 / u2"));
}

#[test]
fn a_phone_goes_back_a_level() {
    let (mut app, _) = start::<Probe>();
    app.press("label:unit").unwrap();
    assert!(app.settle());
    app.press("label:north").unwrap();
    assert!(app.settle());
    assert!(!app.shows("south"), "a phone shows two columns: {:?}", app.screen().texts());
    app.press("label:up").unwrap();
    assert!(app.settle());
    assert!(app.shows("south") && !app.shows("a1"), "{:?}", app.screen().texts());
}

#[test]
fn an_open_branch_looks_the_same_under_the_pointer() {
    let mut app = start_desktop::<Probe>();
    app.press("label:unit").unwrap();
    assert!(app.settle());
    app.press("label:north").unwrap();
    assert!(app.settle());
    app.hover("label:a1").unwrap();
    assert!(app.settle());
    let option = format!("view:{}", app.screen().press_target("label:north").unwrap().unwrap());
    let resting = app.screen().view_style(&option).unwrap().unwrap().background_color;
    app.hover("label:north").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().view_style(&option).unwrap().unwrap().background_color, resting, "the open branch changes under the pointer");
}

#[test]
fn a_column_stays_while_the_next_one_opens() {
    let mut app = start_desktop::<Probe>();
    app.press("label:unit").unwrap();
    assert!(app.settle());
    let before = app.screen().press_target("label:north").unwrap();
    app.press("label:north").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().press_target("label:north").unwrap(), before, "opening a column makes the one before again, and drops the focus in it");
}
