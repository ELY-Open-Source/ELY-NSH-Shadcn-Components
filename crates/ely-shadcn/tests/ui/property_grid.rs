//! 0149 PropertyGrid: an edit reports every value, the reset button puts the first one back, the filter hides other rows.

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
                .labels(vec!["reset".into(), "clear".into()])
                .on_change(move |v: &Vec<String>| said.set(v.join(","))),
        )
        .child(text(move || format!("said:{}", said.get())))
}

/// The value in the field of `name`.
fn value(app: &nsh_testing::Headless, name: &str) -> String {
    app.screen().input_text(&format!("label:{name}")).unwrap().unwrap_or_default().to_string()
}

#[test]
fn edits_report_and_reset_restores() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().matches("label:reset").unwrap(), "a value not changed can be reset");
    app.type_text("label:level", "0\n").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:48000,0"), "{:?}", app.screen().texts());
    app.press("label:reset").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:48000,-6"), "{:?}", app.screen().texts());
    assert_eq!(value(&app, "level"), "-6");
    assert!(!app.screen().matches("label:reset").unwrap());
}

#[test]
fn search_hides_other_rows() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:props", " RATE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("rate") && app.shows("clock") && !app.shows("level") && !app.shows("out"), "{:?}", app.screen().texts());
    app.type_text("label:props", "x").unwrap();
    assert!(app.settle());
    assert!(!app.shows("rate") && !app.shows("clock"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(property_grid().title("props").groups(vec!["clock".into()]).members(vec![0]).properties(vec!["rate".into()]).labels(vec!["reset".into(), "clear".into()]).on_change(move |v: &Vec<String>| said.set(v.join(","))))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_property_without_a_value_takes_one() {
    let (mut app, _) = start::<Bare>();
    app.type_text("label:rate", "96000\n").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:96000"), "{:?}", app.screen().texts());
    assert_eq!(value(&app, "rate"), "96000");
}

#[component]
fn Wordless() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(property_grid().groups(vec!["clock".into()]).members(vec![0]).properties(vec!["rate".into()]).values(vec!["1".into()]).on_change(move |v: &Vec<String>| said.set(v.join(","))))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn without_words_a_changed_value_has_no_button_and_the_filter_is_not_there() {
    let (mut app, seen) = start::<Wordless>();
    app.type_text("label:rate", "2\n").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:2"), "{:?}", app.screen().texts());
    assert_eq!(crate::closed_controls(&mut app, &seen, "shift+tab"), Vec::<String>::new());
    assert_eq!(app.screen().layout_nodes().iter().filter(|n| n.kind == nsh_core::ViewKind::Input).count(), 1);
}
