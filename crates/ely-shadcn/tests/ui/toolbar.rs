//! 0175 Toolbar: a tool reports its index from the bar and from the menu it folds into; one without a group is not lost.

use ely_nsh_shadcn::{ToolbarVariant, toolbar};
use nsh_core::{Size, platform::Os, prelude::*};

use crate::{start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(toolbar().label("tools").tools(vec!["play".into(), "stop".into(), "cut".into()]).groups(vec!["transport".into(), "edit".into()]).members(vec![0, 0, 1]).more("more").on_use(move |i: &u32| got.set(*i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:cut").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:2"), "{:?}", app.screen().texts());
}

#[test]
fn the_arrow_keys_walk_the_tools_across_groups() {
    let mut app = start_desktop::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    app.press_key("right").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("got:2"), "{:?}", app.screen().texts());
}

#[component]
fn Many() -> impl IntoElement {
    let got = signal(-1_i64);
    let tools = (0..12).map(|i| SharedString::from(format!("tool {i}"))).collect::<Vec<_>>();
    view()
        .items_start()
        .child(view().flex_row().child(toolbar().label("tools").tools(tools).groups(vec!["first".into()]).members(vec![0; 6]).more("more").variant(ToolbarVariant::Outline).on_use(move |i: &u32| got.set(*i as i64))))
        .child(text(move || format!("got:{}", got.get())))
}

#[test]
fn tools_that_do_not_fit_are_in_the_menu_and_come_back() {
    let mut app = start_desktop::<Many>();
    assert!(!app.screen().matches("label:tool 11").unwrap());
    app.press("label:more").unwrap();
    assert!(app.settle());
    app.press("label:tool 11").unwrap();
    assert!(app.settle());
    assert!(app.shows("got:11"), "{:?}", app.screen().texts());
    app.set_viewport(Size::new(px(1000.0), px(600.0))).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:tool 11").unwrap() && !app.screen().matches("label:more").unwrap(), "in a row that hugs it the tools come back once there is room");
}

#[component]
fn Nameless() -> impl IntoElement {
    toolbar().label("tools").tools((0..12).map(|i| SharedString::from(format!("tool {i}"))).collect::<Vec<_>>())
}

#[test]
fn a_menu_without_a_name_is_not_there() {
    let (app, _) = start::<Nameless>();
    assert!(app.screen().matches("label:tool 0").unwrap());
}
