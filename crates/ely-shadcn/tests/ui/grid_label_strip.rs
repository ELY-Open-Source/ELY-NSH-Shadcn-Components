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

#[component]
fn Lengths() -> impl IntoElement {
    let strip = |name: &'static str| grid_label_strip().label("strip").names(vec![name.into(); 8]);
    view().child(strip("A")).child(strip("CH1")).child(strip("Kick drum"))
}

#[test]
fn a_finger_hits_every_cell_at_every_width() {
    let (mut app, seen) = start::<Lengths>();
    for wide in (320..=900).step_by(10) {
        app.set_viewport(nsh_core::Size::new(px(wide as f32), px(844.0))).unwrap();
        assert!(app.settle());
        assert_eq!(crate::short_targets(&seen.lock().unwrap()), vec![], "{wide} pt wide");
    }
}

#[component]
fn Gap() -> impl IntoElement {
    grid_label_strip().label("strip").names(vec!["A".into(), " ".into(), "C".into()])
}

#[test]
fn a_channel_without_a_name_keeps_its_place_and_has_no_cell() {
    let (app, _) = start::<Gap>();
    assert_eq!(app.screen().count("role:button"), Ok(2), "{:?}", app.screen().texts());
    let x = |name: &str| app.screen().layout(&format!("label:{name}")).unwrap().unwrap().bounds;
    assert!((x("C").origin.x.0 - x("A").origin.x.0 - (x("A").size.width.0 + 8.0) * 2.0).abs() < 2.0 && x("A").size == x("C").size, "{:?} {:?}", x("A"), x("C"));
}

/// Three banks, the first two without a name; what it reports.
#[component]
fn Sparse() -> impl IntoElement {
    let said = signal(String::new());
    let names: Vec<SharedString> = (0..24).map(|i| if i < 8 || i == 16 { format!("CH{i}").into() } else { " ".into() }).collect();
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(grid_label_strip().label("strip").names(names).labels(vec!["Bank {n}".into(), "Previous bank".into(), "Next bank".into()]).on_bank(move |b: &u32| said.update(|s| s.push_str(&b.to_string()))))
}

#[test]
fn a_bank_without_a_name_is_passed_over() {
    let (mut app, _) = start::<Sparse>();
    app.press("label:Next bank").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:2") && app.shows("Bank 3") && app.shows("CH16"), "{:?}", app.screen().texts());
    assert!(!app.screen().enabled("label:Next bank").unwrap(), "no bank is left after the last named one");
    app.press("label:Previous bank").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:20") && app.shows("Bank 1"), "{:?}", app.screen().texts());
}

/// The first bank says nothing and there are no buttons to leave it.
#[component]
fn Late() -> impl IntoElement {
    let said = signal(String::new());
    let mut names: Vec<SharedString> = vec![" ".into(); 8];
    names.push("Nine".into());
    view().child(text(move || format!("said:{}", said.get()))).child(grid_label_strip().label("strip").names(names).on_bank(move |b: &u32| said.set(b.to_string())))
}

#[test]
fn the_first_bank_with_a_name_shows_and_is_not_reported() {
    let (app, _) = start::<Late>();
    assert!(app.shows("Nine") && app.shows("said:"), "{:?}", app.screen().texts());
}
