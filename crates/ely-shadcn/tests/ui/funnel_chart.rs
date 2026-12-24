//! 0227 FunnelChart: gives each stage's share of the first; a press picks a stage and reads its value and its loss.

use ely_nsh_shadcn::{FunnelChartVariant, funnel_chart};
use nsh_core::{platform::Os, prelude::*};

use crate::{start, start_desktop};

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(funnel_chart().label("pipe").stages(names("boot trim done")).values(vec![80.0, 40.0, 20.0]).unit("units").on_hover(move |i: &Option<u32>| said.set(format!("{i:?}"))))
        .child(funnel_chart().label("steps").stages(names("a")).values(vec![1.0]).variant(FunnelChartVariant::Steps))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_press_reads_a_stage() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("100%") && app.shows("50%") && app.shows("25%") && app.shows("80 → 20 units"), "{:?}", app.screen().texts());
    app.press("label:trim").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Some(1)") && app.shows("40 units · −50.0%"), "{:?}", app.screen().texts());
    app.press("label:boot").unwrap();
    assert!(app.settle());
    assert!(app.shows("80 units"), "the first stage has lost nothing: {:?}", app.screen().texts());
}

#[test]
fn space_picks_a_stage() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("space").unwrap();
    assert!(app.shows("said:Some(1)"), "{:?}", app.screen().texts());
}

#[component]
fn Odd() -> impl IntoElement {
    view()
        .child(funnel_chart().label("grows").stages(names("a b c")).values(vec![10.0, 12.0, 0.0]).variant(FunnelChartVariant::Steps))
        .child(funnel_chart().label("zero").stages(names("x y")).values(vec![0.0, 5.0]))
        .child(funnel_chart().label("none"))
}

#[test]
fn a_stage_can_gain_and_the_first_can_be_empty() {
    let mut app = start_desktop::<Odd>();
    app.press("label:b").unwrap();
    assert!(app.settle());
    assert!(app.shows("12 · +20.0%") && app.shows("120%"), "{:?}", app.screen().texts());
    app.press("label:y").unwrap();
    assert!(app.settle());
    assert!(app.shows("5 · –"), "nothing to gain from: {:?}", app.screen().texts());
    assert!(!app.screen().texts().iter().any(|t| t.contains("NaN") || t.contains("inf")), "{:?}", app.screen().texts());
}

#[component]
fn Endless() -> impl IntoElement {
    let endless = f64::INFINITY;
    view()
        .child(funnel_chart().label("from").stages(names("a b")).values(vec![endless, 1.0]))
        .child(funnel_chart().label("to").stages(names("c d")).values(vec![1.0, endless]))
        .child(funnel_chart().label("all").stages(names("e f")).values(vec![endless, endless]))
}

#[test]
fn a_stage_beside_an_endless_one_has_no_change_and_no_share() {
    let mut app = start_desktop::<Endless>();
    for (stage, reads) in [("b", "1 · –"), ("d", "– · –"), ("f", "– · –")] {
        app.press(&format!("label:{stage}")).unwrap();
        assert!(app.settle());
        assert!(app.shows(reads), "{stage}: {:?}", app.screen().texts());
    }
    let texts = app.screen().texts();
    assert!(!texts.iter().any(|t| t.contains("+–")), "{texts:?}");
    assert_eq!((texts.iter().filter(|t| **t == "–").count(), texts.iter().filter(|t| t.ends_with('%')).count()), (5, 1), "{texts:?}");
}
