//! 0229 ChartLegend: a press hides a series, reports it and tells screen readers; another shows it again.

use ely_nsh_shadcn::{ChartLegendEvent, ChartLegendVariant, chart_legend};
use nsh_core::{Checked, prelude::*};

use crate::{start, start_desktop};

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(chart_legend().label("keys").items(names("mic line")).hidden("hidden").on_toggle(move |e: &ChartLegendEvent| { let ChartLegendEvent::Toggle(i, shown) = e; said.set(format!("{i} {shown}")) }))
        .child(chart_legend().label("stack").items(names("a")).variant(ChartLegendVariant::Column))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_press_hides_and_shows() {
    let (mut app, _) = start::<Probe>();
    app.press("label:line").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:1 false"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().accessibility(Some("label:line, hidden")).unwrap().and_then(|a| a.pressed), Some(Checked::False));
    app.press("label:line, hidden").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:1 true"), "{:?}", app.screen().texts());
}

#[test]
fn a_hidden_name_is_struck_through() {
    let (mut app, _) = start::<Probe>();
    let struck = |app: &nsh_testing::Headless| app.screen().span_style("text:line").unwrap().decoration.line_through;
    assert!(!struck(&app));
    app.press("label:line").unwrap();
    assert!(app.settle());
    assert!(struck(&app), "a hidden series differs by color alone");
}

#[component]
fn Odd() -> impl IntoElement {
    let items = signal(names("same same"));
    view().child(view().label("more").on_press(move || items.set(names("same same last"))).child(text("more"))).child(chart_legend().label("twins").items(move || items.get()).hidden("hidden")).child(chart_legend().label("none"))
}

#[test]
fn series_with_one_name_stay_apart() {
    let mut app = start_desktop::<Odd>();
    app.press("label:same >> nth=1").unwrap();
    assert!(app.settle());
    app.press("label:more").unwrap();
    assert!(app.settle());
    assert_eq!((app.screen().count("label:same"), app.screen().count("label:same, hidden"), app.screen().count("label:last")), (Ok(1), Ok(1), Ok(1)));
}
