//! 0037 TreeSelect: a press on a folder folds it open without choosing it; a leaf chooses; the arrows walk without choosing; the list reopens on the chosen leaf.

use ely_nsh_shadcn::tree_select;
use ely_nsh_shadcn::TreeItem;
use nsh_core::prelude::*;

use crate::{start, start_desktop};

fn buses() -> Vec<TreeItem> {
    let mix = TreeItem::new("mix", "mix bus").children([TreeItem::new("mix-l", "mix l"), TreeItem::new("mix-x", "mix x").disabled(true), TreeItem::new("mix-r", "mix r")]);
    vec![mix, TreeItem::new("aux", "aux")]
}

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(String::from("none"));
    view()
        .child(tree_select().label("bus").items(buses()).placeholder("pick").on_change(move |v: &String| value.set(v.clone())))
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn a_folder_opens_and_a_leaf_chooses() {
    let (mut app, _) = start::<Probe>();
    app.press("label:bus").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:mix bus").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:none"));
    let _ = app.press("text:mix x");
    assert!(app.settle());
    assert!(app.shows("value:none"), "a disabled leaf was chosen");
    app.press("text:mix r").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:mix-r"), "{:?}", app.screen().texts());
    app.press("label:bus").unwrap();
    assert!(app.settle());
    assert!(app.shows("mix l"), "the reopened list hides the chosen leaf: {:?}", app.screen().texts());
}

#[test]
fn the_arrows_walk_without_choosing_and_return_chooses() {
    let mut app = start_desktop::<Probe>();
    app.press("label:bus").unwrap();
    assert!(app.settle());
    app.press_key("down").unwrap();
    app.press_key("right").unwrap();
    app.press_key("down").unwrap();
    app.press_key("down").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:none"), "an arrow chose: {:?}", app.screen().texts());
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:mix-r"), "{:?}", app.screen().texts());
    assert!(!app.shows("aux"), "the list stays open on a choice: {:?}", app.screen().texts());
}
