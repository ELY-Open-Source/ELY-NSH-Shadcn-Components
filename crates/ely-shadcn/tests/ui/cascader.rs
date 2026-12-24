//! 0036 Cascader: each branch opens the next column; a leaf chooses the path and shows it in the box; a way back on phones; the open branch looks open under the pointer.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::cascader;
use ely_nsh_shadcn::TreeItem;
use nsh_core::{prelude::*, time::Clock};

use crate::{start, start_desktop, start_on};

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

#[component]
fn Twins() -> impl IntoElement {
    let side = |id: &'static str, other: &'static str| TreeItem::new(id, id).child(TreeItem::new("other", other));
    view()
        .child(cascader().label("unit").items(vec![side("north", "north rest"), side("south", "south rest")]).value(vec!["south".into(), "other".into()]).separator(" / "))
        .child(cascader().label("gone").items(sites()).value(vec!["n".into(), "nowhere".into()]).placeholder("pick"))
}

#[test]
fn a_path_is_named_along_its_levels() {
    let (app, _) = start::<Twins>();
    assert!(app.shows("south / south rest") && app.shows("pick"), "{:?}", app.screen().texts());
}

#[component]
fn Growing() -> impl IntoElement {
    let more = signal(false);
    let items = move || if more.get() { [sites(), vec![TreeItem::new("e", "east")]].concat() } else { sites() };
    set_interval(Duration::from_secs(1), move || more.set(true));
    view().child(cascader().label("unit").items(items))
}

#[test]
fn an_open_column_follows_the_items_and_a_way_back_is_named_by_its_level() {
    let (mut app, _) = start_on::<Growing>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.press("label:unit").unwrap();
    assert!(app.settle());
    app.run_for(Duration::from_secs(2)).unwrap();
    assert!(app.settle());
    assert!(app.shows("east"), "{:?}", app.screen().texts());
    app.press("label:north").unwrap();
    assert!(app.settle());
    app.press("text:north").unwrap();
    assert!(app.settle());
    assert!(app.shows("south"), "{:?}", app.screen().texts());
}

#[component]
fn Cousins() -> impl IntoElement {
    let branch = |id: &'static str, leaf: &'static str| TreeItem::new(id, id).child(TreeItem::new("other", leaf));
    view().child(cascader().label("unit").items(vec![branch("south", "south rest"), branch("north", "north rest")]).value(vec!["south".into(), "other".into()]).back("up"))
}

#[test]
fn a_leaf_is_chosen_by_its_whole_path() {
    let (mut app, _) = start::<Cousins>();
    app.press("label:unit").unwrap();
    assert!(app.settle());
    assert!(app.screen().selected("label:south rest").unwrap());
    app.press("label:up").unwrap();
    assert!(app.settle());
    app.press("label:north").unwrap();
    assert!(app.settle());
    assert!(!app.screen().selected("label:north rest").unwrap(), "a leaf with the id of the chosen one looks chosen");
}

#[component]
fn Renamed() -> impl IntoElement {
    let late = signal(false);
    set_interval(Duration::from_secs(60), move || late.set(true));
    let items = move || vec![TreeItem::new("n", if late.get() { "nord" } else { "north" }).child(TreeItem::new("a", "a1"))];
    view().child(cascader().label("unit").items(Prop::bind(items)).back("up"))
}

#[test]
fn the_way_back_follows_the_name_of_its_level() {
    let (mut app, _) = start_on::<Renamed>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.press("label:unit").unwrap();
    assert!(app.settle());
    app.press("label:north").unwrap();
    assert!(app.settle());
    app.run_for(Duration::from_secs(61)).unwrap();
    assert!(app.settle());
    assert!(app.shows("nord") && !app.shows("north"), "{:?}", app.screen().texts());
}

#[component]
fn Hollow() -> impl IntoElement {
    let hollow = TreeItem::new("b", "bay").child(TreeItem::new("c", " "));
    let items = vec![TreeItem::new("a", "aisle").children([hollow, TreeItem::new("d", "dock")]), TreeItem::new("s", "south")];
    view().child(cascader().label("unit").items(items).back("up"))
}

#[test]
fn one_press_goes_back_from_a_branch_with_nothing_to_show() {
    let (mut app, _) = start::<Hollow>();
    for name in ["unit", "aisle", "bay"] {
        app.press(&format!("label:{name}")).unwrap();
        assert!(app.settle());
    }
    assert!(app.shows("dock"), "{:?}", app.screen().texts());
    app.press("label:up").unwrap();
    assert!(app.settle());
    assert!(app.shows("south") && !app.shows("dock"), "the way back does nothing: {:?}", app.screen().texts());
}
