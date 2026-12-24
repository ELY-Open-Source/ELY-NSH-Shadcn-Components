//! 0145 PivotTable: totals add up by row and column, a title press sorts, a row press reports.

use ely_nsh_shadcn::pivot_table;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let picked = signal(None::<u32>);
    view()
        .child(
            pivot_table()
                .label("hours")
                .row_field("bench")
                .column_field("week")
                .rows(vec!["b1".into(), "b2".into()])
                .columns(vec!["w1".into(), "w2".into()])
                .values(vec![vec![1.0, 2.0], vec![30.0, 4.0]])
                .total("total")
                .on_select(move |i: &u32| picked.set(Some(*i))),
        )
        .child(text(move || format!("picked:{:?}", picked.get())))
}

/// The row names from top to bottom.
fn names(app: &nsh_testing::Headless) -> Vec<String> {
    app.screen().texts().iter().filter(|t| ["b1", "b2"].contains(t)).map(|t| t.to_string()).collect()
}

#[test]
fn totals_sum_and_presses_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("34") && app.shows("31") && app.shows("37"), "{:?}", app.screen().texts());
    app.press("label:b2").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("picked:Some(1)"), "{:?}", app.screen().texts());
    assert!(app.screen().selected("label:b2").unwrap() && !app.screen().selected("label:b1").unwrap());
    assert_eq!(app.screen().accessibility_description("label:b2").unwrap().as_deref(), Some("w1 30, w2 4, total 34"), "a row's numbers are not heard");
}

#[test]
fn a_title_sorts_turns_the_order_and_gives_the_apps_back() {
    let (mut app, _) = start::<Probe>();
    for (rows, sorts) in [(["b2", "b1"], true), (["b1", "b2"], true), (["b1", "b2"], false)] {
        app.press("label:w1").unwrap();
        assert!(app.settle(), "the app never settled");
        assert_eq!(names(&app), rows);
        assert_eq!(app.screen().selected("label:w1").unwrap(), sorts);
    }
}

#[component]
fn WideNumbers() -> impl IntoElement {
    pivot_table()
        .label("wide")
        .row_field("r")
        .column_field("c")
        .rows(vec!["a".into(), "b".into()])
        .columns(vec!["x".into(), "y".into()])
        .values(vec![vec![999_999_999_999_999.0, 1.0], vec![2.0, 3.0]])
        .total("t")
}

#[test]
fn wide_numbers_and_totals_fit_without_wrapping() {
    let (app, _) = start::<WideNumbers>();
    assert!(app.shows("999999999999999") && app.shows("1000000000000005"), "{:?}", app.screen().texts());
}

#[component]
fn Fractions() -> impl IntoElement {
    pivot_table().label("parts").rows(vec!["a".into(), "b".into()]).columns(vec!["x".into(), "y".into()]).values(vec![vec![0.1, 0.25], vec![0.2]]).total("t")
}

#[test]
fn numbers_keep_their_decimals_and_a_missing_one_counts_as_none() {
    let (app, _) = start::<Fractions>();
    for number in ["0.10", "0.25", "0.35", "0.20", "0.00", "0.30", "0.55"] {
        assert!(app.shows(number), "{number}: {:?}", app.screen().texts());
    }
}

#[test]
fn a_table_without_fields_has_an_empty_corner() {
    let (app, _) = start::<Fractions>();
    assert!(!app.screen().texts().iter().any(|t| t.contains('/')), "{:?}", app.screen().texts());
}

/// The titles over the columns before and after the app changes them, the one sorted by, and the one it should be sorted by then.
const RETITLED: [(&[&str], &[&str], &str, Option<&str>); 12] = [
    (&["w1", "w2"], &["w1"], "w2", None),
    (&["w1", "w2"], &["w1"], "w1", Some("w1")),
    (&["w1", "w2"], &["w1"], "total", Some("total")),
    (&["w1", "w2"], &["w1", "w2", "w3"], "total", Some("total")),
    (&["w1", "w2"], &["w1", "w2", "w3"], "w2", Some("w2")),
    (&["w1", "w2", "w3"], &["w2", "w3"], "w2", Some("w2")),
    (&["w1", "w2", "w3"], &["w2", "w3"], "w1", None),
    (&["w1", "w2"], &["w0", "w1", "w2"], "w1", Some("w1")),
    (&["w1", "w2"], &["w1", "week two"], "w2", Some("week two")),
    (&["w1", "w2"], &[], "total", Some("total")),
    (&["w1", "w2", "w3"], &["w3"], "w3", Some("w3")),
    (&["w1", "w2", "w3"], &["w3", "w2", "w1"], "w3", Some("w3")),
];

/// Which of [`RETITLED`] is shown; the engine renders on a thread of its own.
static CASE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[component]
fn Retitled() -> impl IntoElement {
    let (before, after, ..) = RETITLED[CASE.load(std::sync::atomic::Ordering::SeqCst)];
    let turned = signal(false);
    let titles = move || (if turned.get() { after } else { before }).iter().map(|t| SharedString::from(*t)).collect::<Vec<_>>();
    view()
        .child(ely_nsh_shadcn::button().label("turn").on_press(move || turned.set(true)))
        .child(pivot_table().label("hours").rows(vec!["b1".into(), "b2".into()]).columns(titles).values(vec![vec![1.0, 2.0, 3.0], vec![30.0, 4.0, 5.0]]).total("total"))
}

#[test]
fn a_sort_stays_with_its_column_as_others_come_and_go() {
    for (at, (before, after, sorted, then)) in RETITLED.into_iter().enumerate() {
        CASE.store(at, std::sync::atomic::Ordering::SeqCst);
        let (mut app, _) = start::<Retitled>();
        for press in [format!("label:{sorted}"), "turn".into()] {
            app.press(&press).unwrap();
            assert!(app.settle(), "the app never settled");
        }
        let by: Vec<&str> = after.iter().copied().chain(["total"]).filter(|t| app.screen().selected(&format!("label:{t}")).unwrap()).collect();
        assert_eq!(by, Vec::from_iter(then), "{before:?} by {sorted} became {after:?}");
        assert_eq!(names(&app), if then.is_some_and(|_| !after.is_empty()) { ["b2", "b1"] } else { ["b1", "b2"] }, "{before:?} by {sorted} became {after:?}");
    }
}
