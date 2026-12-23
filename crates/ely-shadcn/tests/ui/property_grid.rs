//! 0149 PropertyGrid: an edit reports every value, the reset key restores the first one, the search hides other rows.

use ely_nsh_shadcn::property_grid;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(
            property_grid()
                .title("props")
                .groups(vec!["clock".into(), "out".into()])
                .members(vec![0, 1])
                .properties(vec!["rate".into(), "level".into()])
                .values(vec!["48000".into(), "-6".into()])
                .placeholder("find")
                .reset("reset")
                .on_change(move |v: &Vec<String>| said.set(v.join(","))),
        )
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn edits_report_and_reset_restores() {
    let (mut app, _) = start::<Probe>();
    app.press("label:level").unwrap();
    assert!(app.settle(), "the app never settled");
    app.type_text("label:level", "0\n").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:48000,0"), "{:?}", app.screen().texts());
    app.press("label:reset").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:48000,-6"), "{:?}", app.screen().texts());
}

#[test]
fn search_hides_other_rows() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:props", "rate").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("48000") && !app.shows("-6"), "{:?}", app.screen().texts());
}
