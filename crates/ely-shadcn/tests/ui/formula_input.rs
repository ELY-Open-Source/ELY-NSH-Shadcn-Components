//! 0262 FormulaInput: return reports the result; a broken formula says so once it is entered; names suggest themselves.

use ely_nsh_shadcn::{FormulaInputVariant, formula_input};
use nsh_core::prelude::*;

use crate::start;

fn field(value: &'static str, variant: FormulaInputVariant) -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            formula_input()
                .label("formula")
                .value(value)
                .functions(vec!["SUM".into(), "AVG".into(), "MIN".into(), "MAX".into(), "RMS".into(), "DB".into()])
                .labels(vec!["broken".into(), "result".into()])
                .variant(variant)
                .on_change(move |t: &String| said.set(format!("[{t}]")))
                .on_submit(move |v: &f64| said.set(format!("{v}"))),
        )
}

#[component]
fn Empty() -> impl IntoElement {
    field("", FormulaInputVariant::Field)
}

#[component]
fn Small() -> impl IntoElement {
    field("MIN(3, 2) / 100000", FormulaInputVariant::Inline)
}

#[component]
fn Wrong() -> impl IntoElement {
    field("SUM(1", FormulaInputVariant::Field)
}

#[test]
fn return_reports_the_result() {
    let (mut app, _) = start::<Empty>();
    assert!(!app.shows("result") && !app.shows("broken"), "{:?}", app.screen().texts());
    app.type_text("label:formula", "SUM(2, 3) * 4\n").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:20") && app.shows("20") && app.shows("result"), "{:?}", app.screen().texts());
}

#[test]
fn a_broken_formula_says_so_once_it_is_entered() {
    let (mut app, _) = start::<Empty>();
    app.type_text("label:formula", "2 +").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.shows("broken"), "{:?}", app.screen().texts());
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:[2 +]") && app.shows("broken"), "{:?}", app.screen().texts());
    assert!(start::<Wrong>().0.shows("broken"));
}

#[test]
fn two_letters_suggest_a_function_and_tab_takes_it() {
    let (mut app, _) = start::<Empty>();
    app.type_text("label:formula", "1 + m").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.shows("MIN"), "{:?}", app.screen().texts());
    app.type_text("label:formula", "a").unwrap();
    assert!(app.settle());
    assert!(app.shows("MAX") && !app.shows("MIN"), "{:?}", app.screen().texts());
    app.press_key("tab").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:[1 + MAX(]"), "{:?}", app.screen().texts());
}

#[test]
fn a_small_result_does_not_read_as_zero() {
    assert!(start::<Small>().0.shows("2.00e-5"));
}

#[component]
fn Wordless() -> impl IntoElement {
    ely_nsh_shadcn::formula_input().label("total")
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Wordless>();
}

#[component]
fn Undefined() -> impl IntoElement {
    field("RMS(0/0)", FormulaInputVariant::Field)
}

#[test]
fn a_result_of_nothing_is_not_submitted() {
    let (mut app, _) = start::<Undefined>();
    assert!(app.shows("broken"), "{:?}", app.screen().texts());
    app.type_text("label:formula", "\n").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:") && app.shows("broken"), "{:?}", app.screen().texts());
}
