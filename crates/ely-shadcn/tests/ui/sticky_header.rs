//! 0299 StickyHeader: section heads and rows show; a pressed row reports its index; the index names every section; counts past the rows show none twice.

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
                .sections(vec!["Analog".into(), "Digital".into()])
                .counts(vec![2, 5])
                .rows(vec!["xlr 1".into(), "xlr 2".into(), "adat".into()])
                .on_select(move |i: &u32| said.set(format!("select {i}"))),
        )
}

#[test]
fn rows_report_their_index() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.screen().matches("role:header[Digital]").unwrap());
    app.press("label:adat").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:select 2"), "{:?}", app.screen().texts());
}

#[test]
fn the_index_has_a_button_for_each_section() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("A") && app.shows("D"), "{:?}", app.screen().texts());
    app.press("role:button[Digital]").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().count("role:button").unwrap(), 5, "three rows and two sections: {:?}", app.screen().texts());
}
