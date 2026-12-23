//! 0163 NavBar: sections that fit stand in the bar, others in its menu; both report the choice; the buttons show only when they are named.

use ely_nsh_shadcn::{NavBarVariant, button, nav_bar};
use nsh_core::{AccessibilityCurrent, Size, prelude::*};

use crate::{start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(nav_bar().label("top").title("unit").items(vec!["mix".into(), "patch".into(), "meters".into(), "presets".into(), "system".into()]).menu("open menu").on_navigate(move |i: &u32| got.set(*i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:open menu").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:meters").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:2"), "{:?}", app.screen().texts());
}

#[component]
fn Hugged() -> impl IntoElement {
    let at = signal(9_u32);
    view()
        .items_start()
        .child(view().flex_row().child(nav_bar().label("top").title("unit").items(["overview", "deployments", "domains", "settings"].map(SharedString::from).to_vec()).menu("open menu").current(at).variant(NavBarVariant::Line)))
        .child(button().label("back to the first").on_press(move || at.set(0)))
}

#[test]
fn in_a_row_that_hugs_it_the_sections_show_once_there_is_room() {
    let mut app = start_desktop::<Hugged>();
    assert!(app.screen().matches("label:open menu").unwrap() && !app.shows("deployments"), "{:?}", app.screen().texts());
    app.set_viewport(Size::new(px(1000.0), px(600.0))).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("deployments") && !app.screen().matches("label:open menu").unwrap(), "{:?}", app.screen().texts());
    app.set_viewport(Size::new(px(320.0), px(600.0))).unwrap();
    assert!(app.settle());
    assert!(app.screen().matches("label:open menu").unwrap());
}

#[test]
fn a_section_past_the_last_marks_none_until_the_app_sets_one() {
    let mut app = start_desktop::<Hugged>();
    app.set_viewport(Size::new(px(1000.0), px(600.0))).unwrap();
    assert!(app.settle());
    let current = |app: &nsh_testing::Headless| app.screen().accessibility_state("label:overview").unwrap().current;
    assert_eq!(current(&app), None);
    app.press("back to the first").unwrap();
    assert!(app.settle());
    assert_eq!(current(&app), Some(AccessibilityCurrent::Page));
}

#[component]
fn Named() -> impl IntoElement {
    let said = signal("nothing");
    view()
        .child(nav_bar().label("top").title("unit").items(vec!["mix".into()]).back("go back").search("find").on_back(move || said.set("back")).on_search(move || said.set("search")))
        .child(nav_bar().label("bare").title("plain").items(vec!["mix".into()]))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn the_buttons_show_when_named_and_report() {
    let (mut app, _) = start::<Named>();
    assert_eq!(app.screen().count("role:button"), Ok(2));
    app.press("label:go back").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:back"));
    app.press("label:find").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:search"), "{:?}", app.screen().texts());
}

#[component]
fn Sparse() -> impl IntoElement {
    let many = || ["overview", "deployments", "domains", "settings"].map(SharedString::from).to_vec();
    view().child(nav_bar().label("top").title("unit").items(many())).child(nav_bar().label("bare").title("a title much longer than a phone is wide, so that nothing fits").menu("open menu"))
}

#[test]
fn a_menu_without_a_name_or_without_sections_is_not_there() {
    let (app, _) = start::<Sparse>();
    assert_eq!(app.screen().count("role:button"), Ok(0));
}
