//! 0036 Cascader: each branch opens the next column; a leaf chooses the path and shows it in the box; the chosen option keeps its ink under the pointer.

use ely_nsh_shadcn::cascader;
use ely_nsh_shadcn::TreeItem;
use nsh_core::prelude::*;

use crate::{start, start_desktop};

fn sites() -> Vec<TreeItem> {
    let mut rack = TreeItem::new("n/a1", "a1");
    rack.children = vec![TreeItem::new("n/a1/u1", "u1"), TreeItem::new("n/a1/u2", "u2")];
    let mut north = TreeItem::new("n", "north");
    north.children = vec![rack];
    vec![north, TreeItem::new("s", "south")]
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
fn a_chosen_option_keeps_its_ink_under_the_pointer() {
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
    assert_eq!(app.screen().view_style(&option).unwrap().unwrap().background_color, resting, "the chosen option turns gray under the pointer, under its paper text");
}
