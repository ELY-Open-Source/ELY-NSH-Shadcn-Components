//! 0024 InlineEdit: a press opens a field; return saves, escape keeps the old text.

use ely_nsh_shadcn::inline_edit;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let (saved, cancels) = (signal(String::new()), signal(0));
    view()
        .child(
            inline_edit()
                .value("BENCH-04")
                .label("edit bench")
                .on_commit(move |t: &String| saved.set(t.clone()))
                .on_cancel(move || cancels.update(|n| *n += 1)),
        )
        .child(text(move || format!("saved:{} cancels:{}", saved.get(), cancels.get())))
}

#[test]
fn return_saves_and_escape_cancels() {
    let (mut app, _) = start::<Probe>();
    app.press("label:edit bench").unwrap();
    assert!(app.settle(), "the app never settled");
    app.type_text("label:edit bench", "BENCH-05\n").unwrap();
    assert!(app.settle());
    assert!(app.shows("saved:BENCH-05 cancels:0"));
    assert!(app.shows("BENCH-05"));
    app.press("label:edit bench").unwrap();
    assert!(app.settle());
    app.type_text("label:edit bench", "X").unwrap();
    app.press_key("escape").unwrap();
    assert!(app.settle());
    assert!(app.shows("saved:BENCH-05 cancels:1"));
    assert!(app.shows("BENCH-05"));
}
