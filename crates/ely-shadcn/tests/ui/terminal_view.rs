//! 0268 TerminalView: the clear key reports Clear; a closed link says so.

use ely_nsh_shadcn::terminal_view;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            terminal_view()
                .label("bench shell")
                .prompt("$ ")
                .lines(vec!["boot ok".into()])
                .labels(vec!["clear".into(), "copy".into(), "linked".into(), "unlinked".into()])
                .on_clear(move || said.set("clear".into())),
        )
}

#[test]
fn the_clear_key_reports_clear() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("unlinked"), "{:?}", app.screen().texts());
    app.press("label:clear").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:clear"), "{:?}", app.screen().texts());
}
