//! 0291 KeyboardShortcutHelp: the filter narrows the rows and names a query with no match; close reports.

use ely_nsh_shadcn::{KeyboardShortcutHelpVariant, keyboard_shortcut_help};
use nsh_core::prelude::*;

use crate::start;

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
