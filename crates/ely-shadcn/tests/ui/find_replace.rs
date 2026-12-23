//! 0264 FindReplace: a query counts its matches, none says so, and the close key reports Close.

use ely_nsh_shadcn::find_replace;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            find_replace()
                .label("search")
                .value("ch1 gain\nch2 gain\nch3 mute")
                .labels(
                    ["find", "replace with", "{n} OF {total}", "NO MATCHES", "prev", "next", "replace", "replace all", "case", "word", "regex", "close"]
                        .map(SharedString::from)
                        .to_vec(),
                )
                .on_close(move || said.set("close".into())),
        )
}

#[test]
fn a_query_counts_and_close_reports() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:find", "gain\n").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("1 OF 2"), "{:?}", app.screen().texts());
    app.type_text("label:find", "z").unwrap();
    assert!(app.settle());
    assert!(app.shows("NO MATCHES"), "{:?}", app.screen().texts());
    app.press("label:close").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:close"));
}
