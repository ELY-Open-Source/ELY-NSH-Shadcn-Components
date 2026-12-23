//! 0267 SpreadsheetGrid: pressing a cell selects it; the formula bar writes it and a formula reads other cells.

use ely_nsh_shadcn::spreadsheet_grid;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            spreadsheet_grid()
                .label("levels")
                .columns(vec!["ch".into(), "db".into()])
                .rows(vec![vec!["A".into(), "2".into()], vec!["B".into(), "3".into()], vec!["sum".into(), "=SUM(B1:B2)".into()]])
                .labels(vec!["sheet".into(), "formula".into(), "cell {name}".into(), "sum".into(), "avg".into()])
                .on_select(move |e: &ely_nsh_shadcn::SpreadsheetGridEvent| said.update(|s| *s += &format!("{e:?};")))
                .on_edit(move |e: &ely_nsh_shadcn::SpreadsheetGridEvent| said.update(|s| *s += &format!("{e:?};"))),
        )
}

#[test]
fn a_cell_selects_and_the_bar_writes_it() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    assert!(app.shows("5"), "{:?}", app.screen().texts());
    app.press("label:cell B1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Select(0, 1);"), "{:?}", app.screen().texts());
    app.press_key("delete").unwrap();
    app.type_text("label:formula", "7\n").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:Select(0, 1);Edit(0, 1, \"\");Edit(0, 1, \"7\");Select(1, 1);") && app.shows("10"), "{:?}", app.screen().texts());
}

#[component]
fn Wordless() -> impl IntoElement {
    ely_nsh_shadcn::spreadsheet_grid().label("sheet")
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Wordless>();
}
