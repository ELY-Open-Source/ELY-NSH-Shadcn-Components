//! 0143 EditableTable: a kept edit reports row, column and text; a word in a number cell is refused and the cell keeps its number.

use ely_nsh_shadcn::editable_table;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let count = signal(0);
    view()
        .child(
            editable_table()
                .label("channels")
                .columns(vec!["ch".into(), "gain".into()])
                .rows(vec![vec!["CH01".into(), "12".into()], vec!["CH02".into(), "6".into()]])
                .edit("edit {cell}")
                .invalid("numbers only")
                .on_change(move |e: &ely_nsh_shadcn::EditableTableEvent| {
                    count.update(|n| *n += 1);
                    said.set(format!("{e:?} after {}", count.get_untracked()));
                }),
        )
        .child(text(move || format!("said:{}", said.get())))
}

/// The text in the field `label`.
fn field(app: &nsh_testing::Headless, label: &str) -> String {
    app.screen().input_text(label).unwrap().unwrap_or_default().to_string()
}

#[test]
fn a_number_saves_and_a_word_is_refused() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:edit CH02 gain", "9\n").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Change(1, 1, \"9\") after 1"), "{:?}", app.screen().texts());
    assert!(!app.shows("numbers only"));
    app.type_text("label:edit CH01 gain", "x\n").unwrap();
    assert!(app.settle());
    assert_eq!(field(&app, "label:edit CH01 gain"), "12", "the refused cell keeps what was typed");
    assert!(app.shows("said:Change(1, 1, \"9\") after 1") && app.shows("numbers only"), "{:?}", app.screen().texts());
    app.type_text("label:edit CH01 gain", "-3.5\n").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:Change(0, 1, \"-3.5\") after 2") && !app.shows("numbers only"), "{:?}", app.screen().texts());
}

#[test]
fn leaving_an_unchanged_cell_reports_nothing_and_escape_puts_the_text_back() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_keys(&["tab", "tab", "tab"]).unwrap();
    assert!(app.settle());
    assert!(app.shows("said:"), "{:?}", app.screen().texts());
    app.type_text("label:edit CH02 gain", "40").unwrap();
    app.press_key("escape").unwrap();
    assert!(app.settle());
    assert_eq!(field(&app, "label:edit CH02 gain"), "6");
    assert!(app.shows("said:"), "{:?}", app.screen().texts());
}

#[component]
fn Refreshed() -> impl IntoElement {
    let rows = signal(vec![vec![SharedString::from("CH01"), "12".into()]]);
    view()
        .child(ely_nsh_shadcn::button().label("refresh").on_press(move || rows.set(vec![vec!["CH07".into(), "30".into()], vec!["CH08".into(), "31".into()]])))
        .child(editable_table().label("channels").columns(vec!["ch".into(), "gain".into()]).rows(rows).edit("edit {cell}").invalid("numbers only"))
}

#[test]
fn other_rows_from_the_app_take_the_place_of_the_edits() {
    let (mut app, _) = start::<Refreshed>();
    app.type_text("label:edit CH01 gain", "x\n").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("numbers only"), "{:?}", app.screen().texts());
    app.press("refresh").unwrap();
    assert!(app.settle());
    assert!(!app.shows("numbers only"), "the note outlives the cell it is about: {:?}", app.screen().texts());
    assert_eq!(field(&app, "label:edit CH07 gain"), "30");
    assert_eq!(field(&app, "label:edit CH08 gain"), "31");
}

#[component]
fn Sparse() -> impl IntoElement {
    let said = signal(String::new());
    let table = editable_table().label("channels").columns(vec!["ch".into(), "gain".into(), "note".into()]).rows(vec![vec!["CH01".into(), "12".into()]]).edit("edit {cell}");
    view().child(table.on_change(move |e: &ely_nsh_shadcn::EditableTableEvent| said.set(format!("{e:?}")))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_cell_its_row_leaves_out_takes_a_text() {
    let (mut app, _) = start::<Sparse>();
    app.type_text("label:edit CH01 note", "solo\n").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Change(0, 2, \"solo\")"), "{:?}", app.screen().texts());
    assert_eq!(field(&app, "label:edit CH01 note"), "solo");
}

#[component]
fn Empty() -> impl IntoElement {
    view().child(editable_table().label("none").columns(vec!["ch".into(), "gain".into()]))
}

#[test]
fn a_line_stands_under_the_titles_only_over_rows() {
    assert_eq!(crate::data_table::line_under(&start::<Empty>().0, "gain"), 0.0, "it doubles the frame's own line");
    assert_eq!(crate::data_table::line_under(&start::<Probe>().0, "gain"), 1.0);
}

#[component]
fn Wordless() -> impl IntoElement {
    editable_table().label("channels").columns(vec!["ch".into(), "gain".into()]).rows(vec![vec!["CH01".into(), "12".into()]])
}

#[test]
fn a_cell_without_words_is_named_by_its_row_and_column() {
    assert_eq!(field(&start::<Wordless>().0, "label:CH01 gain"), "12");
}
