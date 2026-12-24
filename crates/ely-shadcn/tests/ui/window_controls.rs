//! 0284 WindowControls: each button reports; maximize turns into restore; each look keeps its platform's order.

use ely_nsh_shadcn::{WindowControlsVariant, window_controls};
use nsh_core::prelude::*;
use nsh_testing::Headless;

use crate::start;

fn labels() -> Vec<SharedString> {
    vec!["minimize".into(), "maximize".into(), "restore".into(), "close".into()]
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            window_controls()
                .labels(labels())
                .on_minimize(move || said.set("minimize".into()))
                .on_maximize(move |on: &bool| said.set(format!("maximize {on}")))
                .on_close(move || said.set("close".into())),
        )
}

#[test]
fn keys_report_and_maximize_becomes_restore() {
    let (mut app, _) = start::<Probe>();
    app.press("label:minimize").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:minimize"), "{:?}", app.screen().texts());
    app.press("label:maximize").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:maximize true"), "{:?}", app.screen().texts());
    app.press("label:restore").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:maximize false"), "{:?}", app.screen().texts());
    app.press("label:close").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:close"), "{:?}", app.screen().texts());
}

#[component]
fn Mac() -> impl IntoElement {
    view().child(window_controls().labels(labels()).variant(WindowControlsVariant::Mac))
}

/// The buttons from left to right.
fn order(app: &Headless) -> Vec<&'static str> {
    let left = |name: &str| app.screen().layout(&format!("label:{name}")).unwrap().unwrap().bounds.origin.x.0;
    let mut names = ["minimize", "maximize", "close"];
    names.sort_by(|a, b| left(a).total_cmp(&left(b)));
    names.to_vec()
}

#[test]
fn windows_closes_at_the_right_and_the_mac_at_the_left() {
    assert_eq!(order(&start::<Probe>().0), ["minimize", "maximize", "close"]);
    assert_eq!(order(&start::<Mac>().0), ["close", "minimize", "maximize"]);
}

#[component]
fn Named() -> impl IntoElement {
    let labels = || vec!["".into(), "".into(), "".into(), "close".into()];
    view().child(window_controls().labels(labels())).child(window_controls().labels(labels()).variant(WindowControlsVariant::Mac))
}

#[test]
fn a_button_without_a_name_is_not_there() {
    assert_eq!(start::<Named>().0.screen().count("label:close").unwrap(), 2);
}
