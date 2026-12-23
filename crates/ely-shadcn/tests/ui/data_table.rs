//! 0141 DataTable: 100 000 rows, created only near the screen; header presses sort, row presses select; the chosen row keeps its ink under the pointer.

use ely_nsh_shadcn::{DataTableVariant, data_table};
use nsh_core::prelude::*;

use crate::{Seen, broken_words, start, start_desktop};

const ROWS: usize = 100_000;

#[component]
fn Probe() -> impl IntoElement {
    let selected = signal(None::<u32>);
    let rows: Vec<Vec<SharedString>> =
        (0..ROWS).map(|i| vec![format!("R{i:06}").into(), format!("{}", (i * 7919) % ROWS).into()]).collect();
    view()
        .child(text(move || format!("selected:{:?}", selected.get())))
        .child(
            data_table()
                .columns(vec!["id".into(), "qty".into()])
                .rows(rows)
                .label("orders")
                .on_select(move |i: &u32| selected.set(Some(*i))),
        )
}

/// Text views the platforms got.
fn texts(seen: &Seen) -> usize {
    seen.lock().unwrap().iter().filter(|i| matches!(i, nsh_core::MountItem::Create { kind: nsh_core::ViewKind::Text, .. })).count()
}

#[test]
fn only_rows_near_the_screen_exist() {
    let (app, seen) = start::<Probe>();
    assert!(app.shows("R000000"));
    assert!(texts(&seen) < 200, "{} texts made for {ROWS} rows", texts(&seen));
}

#[test]
fn a_header_press_sorts_and_a_second_reverses() {
    let (mut app, _) = start::<Probe>();
    app.press("qty").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("R000000") && app.shows("qty ▲"), "{:?}", app.screen().texts());
    app.press("qty ▲").unwrap();
    assert!(app.settle());
    assert!(app.shows("99999") && !app.shows("R000000"), "{:?}", app.screen().texts());
}

#[test]
fn a_row_press_selects_its_index() {
    let (mut app, _) = start::<Probe>();
    app.press("R000003").unwrap();
    assert!(app.settle());
    assert!(app.shows("selected:Some(3)"));
}


#[component]
fn Ledger() -> impl IntoElement {
    view()
        .child(data_table().columns(vec!["id".into()]).label("none").empty("no rows"))
        .child(data_table().columns(vec!["id".into()]).rows(vec![vec!["R1".into()]]).label("feed").variant(DataTableVariant::Ledger))
}

#[test]
fn the_ledger_numbers_rows_and_no_rows_says_so() {
    let (app, _) = start::<Ledger>();
    assert!(app.shows("no rows"), "{:?}", app.screen().texts());
    assert!(app.shows("000001") && app.shows("R1"), "{:?}", app.screen().texts());
}

#[test]
fn a_chosen_row_keeps_its_ink_under_the_pointer() {
    let mut app = start_desktop::<Probe>();
    app.press("R000003").unwrap();
    assert!(app.settle());
    app.hover("R000001").unwrap();
    assert!(app.settle());
    let row = format!("view:{}", app.screen().press_target("R000003").unwrap().unwrap());
    let resting = app.screen().view_style(&row).unwrap().unwrap().background_color;
    app.hover("R000003").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().view_style(&row).unwrap().unwrap().background_color, resting, "the chosen row turns gray under the pointer, under its paper text");
}

#[component]
fn LateWide() -> impl IntoElement {
    let rows: Vec<Vec<SharedString>> = (0..300)
        .map(|i| {
            if i == 256 {
                vec!["Z-ORDER-IDENTIFIER-PAST-256-000001".into(), "999999999999999".into()]
            } else {
                vec![format!("R{i:03}").into(), format!("{i}").into()]
            }
        })
        .collect();
    data_table().columns(vec!["id".into(), "qty".into()]).rows(rows).label("late")
}

#[test]
fn columns_size_to_rows_past_the_first_256() {
    let (mut app, _) = start::<LateWide>();
    app.press("qty").unwrap();
    assert!(app.settle());
    app.press("qty ▲").unwrap();
    assert!(app.settle());
    assert!(app.shows("Z-ORDER-IDENTIFIER-PAST-256-000001") && app.shows("999999999999999"), "{:?}", app.screen().texts());
    let broken = broken_words(&app);
    assert!(broken.is_empty(), "row 256 clipped or wrapped: {broken:?}");
}
