//! 0029 Combobox: the box opens a searched list; typing narrows it and reports the query; a row chooses its value; on the desktop the keys do it all.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::combobox;
use ely_nsh_shadcn::SelectItem;
use nsh_core::{prelude::*, time::Clock};

use crate::{start, start_desktop, start_on};

#[component]
fn Probe() -> impl IntoElement {
    let (value, query) = (signal(String::from("none")), signal(String::new()));
    let changes = signal(0);
    view()
        .child(
            combobox()
                .label("source")
                .items(vec![SelectItem::new("a", "alpha"), SelectItem::new("b", "beta").disabled(true), SelectItem::new("c", "gamma"), SelectItem::new("d", "delta")])
                .placeholder("pick")
                .search("find")
                .empty("no source")
                .on_query(move |q: &String| query.set(q.clone()))
                .on_change(move |v: &String| {
                    value.set(v.clone());
                    changes.update(|n| *n += 1);
                }),
        )
        .child(text(move || format!("value:{} query:{} changes:{}", value.get(), query.get(), changes.get())))
}

#[test]
fn typing_filters_and_a_row_chooses() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("pick"));
    app.press("label:source").unwrap();
    assert!(app.settle(), "the app never settled");
    app.type_text("label:find", "ga").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:none query:ga changes:0"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().count("label:alpha").unwrap(), 0);
    app.press("label:gamma").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:c query:ga changes:1"), "{:?}", app.screen().texts());
    assert!(app.shows("gamma") && !app.shows("pick"), "the box does not show the choice: {:?}", app.screen().texts());
}

#[test]
fn a_query_without_matches_says_so_and_a_disabled_row_takes_no_press() {
    let (mut app, _) = start::<Probe>();
    app.press("label:source").unwrap();
    assert!(app.settle());
    let _ = app.press("label:beta");
    assert!(app.settle());
    assert!(app.shows("value:none query: changes:0"), "a disabled row was chosen: {:?}", app.screen().texts());
    app.type_text("label:find", "zz").unwrap();
    assert!(app.settle());
    assert!(app.shows("no source"), "{:?}", app.screen().texts());
}

#[test]
fn typing_on_the_closed_box_opens_it_and_the_keys_choose() {
    let mut app = start_desktop::<Probe>();
    app.press_key("tab").unwrap();
    app.press_char("a").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:none query:a changes:0"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().input_text("label:find").unwrap(), Some("a"));
    app.press_key("down").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:c query:a changes:1"), "Down passes over the disabled row: {:?}", app.screen().texts());
    app.press_key("down").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().input_text("label:find").unwrap(), Some(""), "Down does not open the list again");
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:c query:a changes:1"), "the list does not start on the chosen row: {:?}", app.screen().texts());
}

#[test]
fn escape_closes_the_list_with_a_query_in_it() {
    let mut app = start_desktop::<Probe>();
    app.press("label:source").unwrap();
    assert!(app.settle());
    app.type_text("label:find", "al").unwrap();
    app.press_key("escape").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().count("label:find").unwrap(), 0, "{:?}", app.screen().texts());
    assert!(app.shows("value:none query:al changes:0"), "{:?}", app.screen().texts());
}

#[component]
fn Plain() -> impl IntoElement {
    view().child(combobox().label("source").items(vec![SelectItem::new("a", "alpha")]))
}

#[test]
fn a_search_row_without_words_is_named_by_the_box() {
    let mut app = start_desktop::<Plain>();
    app.press("label:source").unwrap();
    assert!(app.settle());
    let nodes = app.screen().layout_nodes();
    let input = nodes.iter().find(|n| n.kind == nsh_core::ViewKind::Input).unwrap().id;
    let node = app.screen().accessibility(Some(&format!("view:{input}"))).unwrap().unwrap();
    assert_eq!(node.label.as_deref(), Some("source"));
}

#[component]
fn Closing() -> impl IntoElement {
    let off = signal(false);
    set_interval(Duration::from_secs(1), move || off.set(true));
    view().child(combobox().label("source").items(vec![SelectItem::new("a", "alpha")]).search("find").disabled(off))
}

#[test]
fn a_box_disabled_while_open_closes_its_sheet() {
    let (mut app, _) = start_on::<Closing>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.press("label:source").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().count("label:find").unwrap(), 1);
    app.run_for(Duration::from_secs(2)).unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().count("label:find").unwrap(), 0, "{:?}", app.screen().texts());
}

#[component]
fn Paused() -> impl IntoElement {
    let minutes = signal(0);
    set_interval(Duration::from_secs(60), move || minutes.update(|n| *n += 1));
    view().child(combobox().label("source").items(vec![SelectItem::new("a", "alpha")]).search("find").disabled(Prop::bind(move || minutes.get() == 1)))
}

#[test]
fn a_list_closed_by_disabling_stays_closed() {
    let (mut app, _) = start_on::<Paused>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.press("label:source").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().count("label:find").unwrap(), 1);
    for _ in 0..2 {
        app.run_for(Duration::from_secs(60)).unwrap();
        assert!(app.settle());
        assert_eq!(app.screen().accessibility_state("role:combobox").unwrap().expanded, Some(false));
    }
    assert_eq!(app.screen().count("label:find").unwrap(), 0, "the list opened by itself");
}
