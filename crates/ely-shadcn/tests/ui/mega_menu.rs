//! 0174 MegaMenu: a name opens its panel, under a press or the pointer; a link reports its column and index, the featured note itself.

use std::time::Duration;

use ely_nsh_shadcn::{MegaMenuEvent, MegaMenuVariant, mega_menu};
use nsh_core::prelude::*;

use crate::{past_edges, start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(mega_menu().label("site").triggers(vec!["hardware".into(), "tools".into()]).columns(vec![vec!["analog".into(), "digital".into()], vec!["docs".into()]]).links(vec![vec!["preamps".into()], vec!["adat".into(), "clock".into()], vec!["pinout".into()]]).on_open(move |e: &MegaMenuEvent| {
        if let MegaMenuEvent::Open(a, b) = e {
            got.set((*a * 10 + *b) as i64);
        }
    })).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:hardware").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:clock").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:11"), "{:?}", app.screen().texts());
}

#[test]
fn a_press_after_the_pointer_opened_it_leaves_it_open_and_leaving_closes_it() {
    let mut app = start_desktop::<Probe>();
    app.hover("label:tools").unwrap();
    assert!(app.settle());
    assert!(app.shows("pinout"), "{:?}", app.screen().texts());
    app.press("label:tools").unwrap();
    assert!(app.settle());
    assert!(app.shows("pinout"), "the press closed what the pointer had just opened: {:?}", app.screen().texts());
    app.hover("text:got:-1").unwrap();
    app.wait(Duration::from_millis(800)).unwrap();
    assert!(!app.shows("pinout"), "it stays after the pointer left: {:?}", app.screen().texts());
}

#[component]
fn Featured() -> impl IntoElement {
    let got = signal("nothing");
    let menu = move |label: &'static str, variant: MegaMenuVariant| {
        mega_menu()
            .label("site")
            .triggers(vec![label.into()])
            .columns(vec![vec!["build".into(), "observe".into()]])
            .links(vec![vec![format!("{label} link").into()], vec!["logs".into()]])
            .notes(vec![vec!["a line under it".into()]])
            .feature(vec!["news".into(), "what is new in this release".into(), "read".into()])
            .variant(variant)
            .on_feature(move || got.set("feature"))
    };
    view().child(menu("all", MegaMenuVariant::Default)).child(menu("columns", MegaMenuVariant::Columns)).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn the_note_shows_beside_the_columns_of_the_default_look_only() {
    let (mut app, seen) = start::<Featured>();
    app.press("label:columns").unwrap();
    assert!(app.settle());
    assert!(app.shows("a line under it") && !app.shows("news"), "{:?}", app.screen().texts());
    app.press("label:columns link").unwrap();
    assert!(app.settle());
    app.press("label:all").unwrap();
    assert!(app.settle());
    assert_eq!(past_edges(&app, &seen.lock().unwrap()), Vec::<String>::new());
    app.press("label:read").unwrap();
    app.wait(Duration::from_millis(400)).unwrap();
    assert!(app.shows("got:feature") && !app.shows("news"), "{:?}", app.screen().texts());
}

#[component]
fn Growing() -> impl IntoElement {
    let first = signal(vec![SharedString::from("build")]);
    let columns = move || vec![first.get(), vec!["".into()]];
    view()
        .child(mega_menu().label("site").triggers(vec!["products".into(), "docs".into()]).columns(columns).links(vec![vec!["deploy".into()], vec!["logs".into()], vec!["guides".into()]]))
        .child(ely_nsh_shadcn::button().label("grow").on_press(move || first.set(vec!["build".into(), "observe".into()])))
}

#[test]
fn an_open_panel_keeps_to_its_own_links_as_a_menu_before_it_grows() {
    let mut app = start_desktop::<Growing>();
    app.press("label:docs").unwrap();
    assert!(app.settle());
    assert!(app.shows("logs") && !app.shows("guides"), "{:?}", app.screen().texts());
    assert!(!app.screen().texts().iter().any(|t| t.is_empty()), "a column without a title has no heading: {:?}", app.screen().texts());
    app.press("label:grow").unwrap();
    app.wait(Duration::from_millis(600)).unwrap();
    if !app.shows("guides") {
        app.press("label:docs").unwrap();
        assert!(app.settle());
    }
    assert!(app.shows("guides") && !app.shows("logs"), "{:?}", app.screen().texts());
}
