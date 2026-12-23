//! 0168 MenuBar: a menu's name opens its rows; choosing one reports the menu and index; the arrow keys and the pointer move along the bar.

use std::time::Duration;

use ely_nsh_shadcn::{MenuBarEvent, menu_bar};
use nsh_core::{platform::Os, prelude::*};
use nsh_testing::Headless;

use crate::{start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(menu_bar().label("bar").menus(vec!["file".into(), "edit".into()]).items(vec![vec!["new".into(), "save".into()], vec!["undo".into()]]).on_select(move |e: &MenuBarEvent| {
        let MenuBarEvent::Select(a, b) = e;
        got.set((*a * 10 + *b) as i64);
    })).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:file").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:save").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:1"), "{:?}", app.screen().texts());
}

/// Longer than a menu takes to fade away.
const FADE: Duration = Duration::from_millis(400);

/// The bar where views hear the keys.
fn keyed() -> Headless {
    let mut app = start_desktop::<Probe>();
    app.set_environment("linux", |e| e.os = Os::Linux).unwrap();
    app
}

#[test]
fn right_and_left_move_the_open_menu_around_the_ends() {
    let mut app = keyed();
    app.press_key("tab").unwrap();
    app.press_key("down").unwrap();
    assert!(app.settle());
    assert!(app.shows("new"), "{:?}", app.screen().texts());
    app.press_key("right").unwrap();
    app.wait(FADE).unwrap();
    assert!(app.shows("undo") && !app.shows("new"), "{:?}", app.screen().texts());
    app.press_key("down").unwrap();
    app.press_key("right").unwrap();
    app.wait(FADE).unwrap();
    assert!(app.shows("new") && !app.shows("undo"), "{:?}", app.screen().texts());
}

#[test]
fn right_moves_between_the_names_while_no_menu_is_open() {
    let mut app = keyed();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("undo") && !app.shows("new"), "{:?}", app.screen().texts());
}

#[test]
fn with_a_menu_open_the_pointer_opens_the_next_one() {
    let mut app = start_desktop::<Probe>();
    app.hover("label:edit").unwrap();
    assert!(app.settle());
    assert!(!app.shows("undo"), "a pointer alone opens nothing: {:?}", app.screen().texts());
    app.hover("label:file").unwrap();
    app.press("label:file").unwrap();
    assert!(app.settle());
    app.hover("label:edit").unwrap();
    app.wait(FADE).unwrap();
    assert!(app.shows("undo") && !app.shows("save"), "{:?}", app.screen().texts());
}
