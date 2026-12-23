//! 0180 HamburgerMenu: the button opens the drawer or the panel and is named by what it does next; a destination reports it and closes the menu.

use ely_nsh_shadcn::{HamburgerMenuVariant, hamburger_menu};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(hamburger_menu().open("open nav").close("close nav").items(vec!["console".into(), "meters".into()]).on_navigate(move |i: &u32| got.set(*i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:open nav").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:meters").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:1"), "{:?}", app.screen().texts());
}

#[component]
fn Unfolding() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(hamburger_menu().open("open nav").close("close nav").items(vec!["console".into(), "meters".into()]).footer("pro plan").variant(HamburgerMenuVariant::Panel).on_navigate(move |i: &u32| got.set(*i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn the_panel_opens_in_the_page_and_closes_on_the_button_or_a_choice() {
    let (mut app, _) = start::<Unfolding>();
    assert!(!app.shows("console") && !app.shows("pro plan"), "{:?}", app.screen().texts());
    app.press("label:open nav").unwrap();
    assert!(app.settle());
    assert!(app.shows("console") && app.shows("pro plan"), "{:?}", app.screen().texts());
    app.press("label:close nav").unwrap();
    assert!(app.settle());
    assert!(!app.shows("console"), "{:?}", app.screen().texts());
    app.press("label:open nav").unwrap();
    assert!(app.settle());
    app.press("label:console").unwrap();
    assert!(app.settle());
    assert!(app.shows("got:0") && !app.shows("console"), "{:?}", app.screen().texts());
}
