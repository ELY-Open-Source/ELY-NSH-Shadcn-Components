//! 0291 KeyboardShortcutHelp: the filter narrows the rows and names a query with no match; close reports.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::{KeyboardShortcutHelpVariant, keyboard_shortcut_help, tokens::motion};
use nsh_core::{prelude::*, time::Clock};

use crate::{start, start_on};

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            keyboard_shortcut_help()
                .groups(vec!["transport".into(), "window".into()])
                .members(vec![0, 1])
                .actions(vec!["Start playback".into(), "Close window".into()])
                .keys(vec!["SPACE".into(), "CTRL+W".into()])
                .labels(vec!["shortcuts".into(), "filter".into(), "no match {query}".into(), "close help".into()])
                .variant(KeyboardShortcutHelpVariant::Card)
                .on_close(move || said.set("close".into())),
        )
}

#[test]
fn filters_and_names_the_query() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("Start playback"), "{:?}", app.screen().texts());
    app.type_text("label:filter", "close").unwrap();
    assert!(app.settle());
    assert!(!app.shows("Start playback"), "{:?}", app.screen().texts());
    assert!(app.shows("Close window"), "{:?}", app.screen().texts());
    app.type_text("label:filter", "zz").unwrap();
    assert!(app.settle());
    assert!(app.shows("no match closezz"), "{:?}", app.screen().texts());
    app.press("label:close help").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:close"), "{:?}", app.screen().texts());
}

#[component]
fn Zoom() -> impl IntoElement {
    keyboard_shortcut_help().groups(vec!["view".into()]).members(vec![0, 0]).actions(vec!["Zoom in".into(), "Nothing".into()]).keys(vec!["Ctrl++".into()]).labels(vec!["shortcuts".into(), "filter".into()]).variant(KeyboardShortcutHelpVariant::Card)
}

#[test]
fn a_plus_is_a_key_and_missing_keys_and_names_leave_nothing() {
    let (app, _) = start::<Zoom>();
    assert!(app.shows("Ctrl") && app.shows("+") && app.shows("Nothing"), "{:?}", app.screen().texts());
    assert!(!app.screen().texts().iter().any(|t| t.is_empty()), "{:?}", app.screen().texts());
}

#[component]
fn Reload() -> impl IntoElement {
    keyboard_shortcut_help().groups(vec!["view".into()]).members(vec![0]).actions(vec!["Reload page".into()]).keys(vec!["Ctrl+F5".into()]).labels(vec!["shortcuts".into(), "filter".into()]).variant(KeyboardShortcutHelpVariant::Card)
}

#[test]
fn a_shortcut_pressed_again_stays_lit_its_whole_time() {
    let (mut app, _) = start_on::<Reload>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.set_environment("linux", |e| e.os = nsh_core::platform::Os::Linux).unwrap();
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.pause_clock().unwrap();
    let look = |app: &nsh_testing::Headless| format!("{:?}", app.screen().span_style("text:Reload page").unwrap());
    let resting = look(&app);
    let most = Duration::from_millis((motion::HOLD * 0.7) as u64);
    for _ in 0..2 {
        app.press_key("ctrl+f5").unwrap();
        app.run_for(most).unwrap();
        assert_ne!(look(&app), resting, "the row is not lit");
    }
    app.run_for(most).unwrap();
    assert_eq!(look(&app), resting);
}

fn fieldless(variant: KeyboardShortcutHelpVariant, title: &'static str, group: &'static str) -> impl IntoElement {
    keyboard_shortcut_help().groups(vec![group.into()]).members(vec![0]).actions(vec!["Reload page".into()]).keys(vec!["Ctrl+F5".into()]).labels(vec![title.into(), " ".into()]).variant(variant).open(true)
}

#[component]
fn FieldlessCard() -> impl IntoElement {
    fieldless(KeyboardShortcutHelpVariant::Card, "shortcuts", "view")
}

#[component]
fn FieldlessDialog() -> impl IntoElement {
    fieldless(KeyboardShortcutHelpVariant::Dialog, "shortcuts", "view")
}

#[component]
fn Wordless() -> impl IntoElement {
    fieldless(KeyboardShortcutHelpVariant::Card, " ", "view")
}

#[component]
fn Nameless() -> impl IntoElement {
    fieldless(KeyboardShortcutHelpVariant::Card, " ", " ")
}

#[test]
fn without_a_search_field_the_keyboard_still_comes_to_the_shortcuts() {
    for (name, (mut app, _)) in [("card", start::<FieldlessCard>()), ("dialog", start::<FieldlessDialog>()), ("wordless", start::<Wordless>()), ("nameless", start::<Nameless>())] {
        app.set_environment("linux", |e| e.os = nsh_core::platform::Os::Linux).unwrap();
        let look = |app: &nsh_testing::Headless| format!("{:?}", app.screen().span_style("text:Reload page").unwrap());
        let resting = look(&app);
        app.press_key("tab").unwrap();
        app.press_key("ctrl+f5").unwrap();
        assert_ne!(look(&app), resting, "{name}: the row is not lit");
        let called = match name {
            "card" | "dialog" => "shortcuts",
            "wordless" => "view",
            _ => "Reload page",
        };
        assert!(app.screen().matches(&format!("role:group[{called}]")).unwrap(), "{name}: the list is not called {called}");
    }
}
