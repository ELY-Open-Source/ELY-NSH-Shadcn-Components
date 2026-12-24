//! 0178 Spotlight: typing narrows the results; the down arrow moves the highlight, Return opens it; a category shows only its own; Escape asks to close.

use ely_nsh_shadcn::{SpotlightEvent, SpotlightVariant, spotlight};
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(spotlight().label("search").placeholder("find").categories(vec!["presets".into(), "channels".into()]).results(vec![vec!["drum bus".into()], vec!["ch 01 drums".into(), "ch 04 keys".into()]]).empty("none for {query}").on_open(move |e: &SpotlightEvent| {
        if let SpotlightEvent::Open(a, b) = e {
            got.set((*a * 10 + *b) as i64);
        }
    })).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:search", "ch").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("down").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("enter").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:11"), "{:?}", app.screen().texts());
    app.type_text("label:search", "zz").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("none for chzz"), "{:?}", app.screen().texts());
}

#[component]
fn Detailed() -> impl IntoElement {
    let closed = signal(false);
    view()
        .child(
            spotlight()
                .label("search")
                .categories(vec!["projects".into(), "guides".into()])
                .results(vec![vec!["web".into(), "api".into()], vec!["rollbacks".into()]])
                .details(vec![vec!["web is up".into(), "api is down".into()], vec!["go back a release".into()]])
                .on_close(move || closed.set(true)),
        )
        .child(text(move || format!("closed:{}", closed.get())))
}

#[test]
fn the_pane_follows_the_highlight_and_a_category_shows_only_its_own() {
    let (mut app, _) = start::<Detailed>();
    assert!(app.shows("web is up") && !app.shows("api is down"), "{:?}", app.screen().texts());
    app.press("role:button[guides]").unwrap();
    assert!(app.settle());
    assert!(app.shows("go back a release") && !app.shows("api"), "{:?}", app.screen().texts());
    app.press("role:button[guides]").unwrap();
    assert!(app.settle());
    assert!(app.shows("api"), "a second press shows all again: {:?}", app.screen().texts());
}

#[test]
fn escape_clears_the_search_then_asks_to_close() {
    let (mut app, _) = start::<Detailed>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.type_text("label:search", "api").unwrap();
    app.press_key("escape").unwrap();
    assert!(app.settle());
    assert!(app.shows("rollbacks") && app.shows("closed:false"), "{:?}", app.screen().texts());
    app.press_key("escape").unwrap();
    assert!(app.settle());
    assert!(app.shows("closed:true"), "{:?}", app.screen().texts());
}

#[component]
fn Listed() -> impl IntoElement {
    spotlight().label("search").categories(vec!["projects".into()]).results(vec![vec!["web".into(), "api".into()]]).details(vec![vec!["web is up".into(), "api is down".into()]]).variant(SpotlightVariant::List)
}

#[test]
fn the_list_shows_every_detail() {
    let (app, _) = start::<Listed>();
    assert!(app.shows("web is up") && app.shows("api is down"), "{:?}", app.screen().texts());
}

#[component]
fn Shrinking() -> impl IntoElement {
    let kinds = signal(vec![SharedString::from("projects"), SharedString::from("guides")]);
    let results = move || kinds.with(|k| if k.len() > 1 { vec![vec!["web".into()], vec!["rollbacks".into()]] } else { vec![vec!["web".into()]] });
    view().child(spotlight().label("search").categories(kinds).results(results).empty("nothing")).child(ely_nsh_shadcn::button().label("shrink").on_press(move || kinds.set(vec!["projects".into()])))
}

#[test]
fn a_chosen_category_that_is_gone_no_longer_narrows() {
    let (mut app, _) = start::<Shrinking>();
    app.press("role:button[guides]").unwrap();
    assert!(app.settle());
    app.press("label:shrink").unwrap();
    assert!(app.settle());
    assert!(app.shows("web") && !app.shows("nothing"), "{:?}", app.screen().texts());
}

#[test]
fn the_field_has_the_name_and_nothing_around_it_is_a_search_box() {
    let (app, seen) = start::<Probe>();
    let items = seen.lock().unwrap();
    let named = app.screen().layout_nodes().into_iter().filter(|n| n.kind == nsh_core::ViewKind::Input).filter(|n| items.iter().rev().find_map(|item| match item {
        nsh_core::MountItem::ViewProps { id, props } if *id == n.id => Some(props.accessibility.label.as_ref().is_some_and(|l| !l.trim().is_empty())),
        _ => None,
    }) == Some(true)).count();
    assert_eq!(named, 1);
    let boxes: Vec<_> = app.screen().layout_nodes().iter().map(|n| n.id).filter(|&id| items.iter().rev().any(|item| matches!(item, nsh_core::MountItem::ViewProps { id: of, props } if *of == id && props.accessibility.role == AccessibilityRole::Search))).collect();
    assert!(boxes.is_empty(), "{boxes:?}");
}
