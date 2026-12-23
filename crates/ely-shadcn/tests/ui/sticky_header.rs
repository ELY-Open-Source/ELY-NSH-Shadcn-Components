//! 0299 StickyHeader: section heads and rows show; a pressed row reports its index.

use ely_nsh_shadcn::sticky_header;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            sticky_header()
                .label("directory")
                .sections(vec!["ANALOG".into(), "DIGITAL".into()])
                .counts(vec![2, 1])
                .rows(vec!["xlr 01".into(), "xlr 02".into(), "adat".into()])
                .on_select(move |i: &u32| said.set(format!("select {i}"))),
        )
}

#[test]
fn rows_report_their_index() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("DIGITAL"), "{:?}", app.screen().texts());
    app.press("label:adat").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:select 2"), "{:?}", app.screen().texts());
}
