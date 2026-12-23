//! 0037 TreeSelect: a press on a folder's text folds it open without choosing it; a press on a leaf's label chooses it; the list reopens on that leaf.

use ely_nsh_shadcn::tree_select;
use ely_nsh_shadcn::TreeItem;
use nsh_core::prelude::*;

use crate::start;

fn buses() -> Vec<TreeItem> {
    let mut mix = TreeItem::new("mix", "mix bus");
    mix.children = vec![TreeItem::new("mix-l", "mix l"), TreeItem::new("mix-r", "mix r")];
    vec![mix]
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
    app.press("text:MIX BUS").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:none"));
    app.press("text:MIX R").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:mix-r"), "{:?}", app.screen().texts());
    app.press("label:bus").unwrap();
    assert!(app.settle());
    assert!(app.shows("MIX L"), "the reopened list hides the chosen leaf: {:?}", app.screen().texts());
}
