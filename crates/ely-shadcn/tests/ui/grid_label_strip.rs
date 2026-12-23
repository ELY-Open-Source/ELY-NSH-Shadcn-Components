//! 0357 GridLabelStrip: a cell press chooses a channel; the bank buttons page the names.

use ely_nsh_shadcn::grid_label_strip;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let names: Vec<SharedString> = (1..=16).map(|i| SharedString::from(format!("CH{i}"))).collect();
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            grid_label_strip()
                .label("strip")
                .names(names)
                .labels(vec!["Bank {n}".into(), "Previous bank".into(), "Next bank".into()])
                .on_select(move |i: &u32| said.set(format!("select {i}")))
                .on_bank(move |b: &u32| said.set(format!("bank {b}"))),
        )
}

#[test]
fn select_and_bank() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("Bank 1") && app.shows("CH3"), "{:?}", app.screen().texts());
    app.press("label:CH3").unwrap();
    assert!(app.shows("said:select 2"), "{:?}", app.screen().texts());
    app.press("label:Next bank").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:bank 1") && app.shows("Bank 2") && app.shows("CH11"), "{:?}", app.screen().texts());
}

#[component]
fn Ten() -> impl IntoElement {
    grid_label_strip().label("strip").names((1..=10).map(|i| format!("CH{i}").into()).collect::<Vec<SharedString>>()).value(9)
}

#[test]
fn a_bank_has_no_cells_past_the_last_channel() {
    let (app, _) = start::<Ten>();
    assert_eq!(app.screen().count("role:button"), Ok(2), "{:?}", app.screen().texts());
    assert!(app.shows("CH9") && app.shows("CH10"), "{:?}", app.screen().texts());
}
