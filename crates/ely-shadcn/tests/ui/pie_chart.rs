//! 0215 PieChart: the list gives each slice's value and share; it picks one by touch, and a donut's hole reads it.

use ely_nsh_shadcn::{PieChartVariant, pie_chart};
use nsh_core::prelude::*;

use crate::{start, start_desktop};

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(pie_chart().label("load").slices(names("eq idle")).values(vec![1.0, 3.0]).unit("pct").total("total").variant(PieChartVariant::Donut).on_hover(move |i: &Option<u32>| said.set(format!("{i:?}"))))
        .child(pie_chart().label("share").slices(names("a")).values(vec![2.0]))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn the_list_picks_a_slice_and_lets_it_go() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("25.0%") && app.shows("75.0%") && app.shows("4 pct") && app.shows("total") && app.shows("100.0%"), "{:?}", app.screen().texts());
    app.press("label:idle").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Some(1)") && !app.shows("total") && !app.shows("4 pct"), "the hole still reads the total: {:?}", app.screen().texts());
    let row = app.screen().accessibility(Some("label:idle")).unwrap().expect("the row is an element");
    assert_eq!((row.pressed, row.value.as_deref()), (Some(nsh_core::Checked::True), Some("3 pct, 75.0%")));
    app.press("label:idle").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:None") && app.shows("total"), "{:?}", app.screen().texts());
}

#[component]
fn Odd() -> impl IntoElement {
    view()
        .child(pie_chart().label("holes").slices(names("a b c")).values(vec![1.0, 0.0, -4.0]).variant(PieChartVariant::Donut))
        .child(pie_chart().label("thirds").slices(names("x y z")).values(vec![1.0, 1.0, 1.0]))
        .child(pie_chart().label("none").variant(PieChartVariant::Donut))
}

#[test]
fn what_has_no_slice_takes_no_share() {
    let app = start_desktop::<Odd>();
    let texts = app.screen().texts();
    assert!(texts.contains(&"100.0%") && texts.contains(&"0.0%") && texts.contains(&"33.3%"), "{texts:?}");
    assert!(!texts.iter().any(|t| t.contains("NaN") || t.contains("inf")), "{texts:?}");
}
