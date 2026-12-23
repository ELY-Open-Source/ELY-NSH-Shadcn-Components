//! 0262 FormulaInput: return reports the result; a broken formula reports nothing and shows the error.

use ely_nsh_shadcn::formula_input;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            formula_input()
                .label("formula")
                .functions(vec!["SUM".into(), "AVG".into(), "MIN".into(), "MAX".into(), "RMS".into(), "DB".into()])
                .labels(vec!["broken".into(), "result".into()])
                .on_submit(move |v: &f64| said.set(format!("{v}"))),
        )
}

#[test]
fn return_reports_the_result() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:formula", "SUM(2, 3) * 4\n").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:20"), "{:?}", app.screen().texts());
}

#[test]
fn a_broken_formula_shows_the_error() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:formula", "2 +\n").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:") && app.shows("broken"), "{:?}", app.screen().texts());
}
