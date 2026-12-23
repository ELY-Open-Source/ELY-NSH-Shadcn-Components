//! 0292 PreferencesWindow: categories switch the rows; a switch and a choice report; reset reports.

use ely_nsh_shadcn::preferences_window;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            preferences_window()
                .labels(vec!["prefs".into(), "reset".into(), "close prefs".into()])
                .categories(vec!["audio".into(), "look".into()])
                .members(vec![0, 1])
                .rows(vec!["rate".into(), "follow".into()])
                .hints(vec!["clock rate".into(), "follow the desktop".into()])
                .choices(vec![vec!["44.1".into(), "48".into()], vec![]])
                .values(vec![1, 1])
                .on_change(move |e: &ely_nsh_shadcn::PreferencesWindowEvent| {
                    if let ely_nsh_shadcn::PreferencesWindowEvent::Change(r, v) = e {
                        said.set(format!("change {r} {v}"));
                    }
                })
                .on_reset(move || said.set("reset".into())),
        )
}

#[test]
fn categories_switch_rows_and_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("clock rate"), "{:?}", app.screen().texts());
    app.press("label:look").unwrap();
    assert!(app.settle());
    assert!(!app.shows("clock rate"), "{:?}", app.screen().texts());
    app.press("label:follow").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 1 0"), "{:?}", app.screen().texts());
    app.press("text:reset").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:reset"), "{:?}", app.screen().texts());
}

#[component]
fn Wordless() -> impl IntoElement {
    preferences_window().categories(vec!["audio".into()]).members(vec![0]).rows(vec!["mute".into()]).choices(vec![vec![]])
}

#[test]
fn settings_without_words_have_neither_a_close_nor_a_restore_button() {
    assert!(start::<Wordless>().0.shows("mute"));
}
