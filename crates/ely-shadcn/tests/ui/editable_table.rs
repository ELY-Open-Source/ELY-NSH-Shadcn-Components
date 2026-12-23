//! 0143 EditableTable: a kept edit reports row, column and text; a word in a number cell is refused and the cell keeps its number.

use ely_nsh_shadcn::editable_table;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(
            editable_table()
                .label("channels")
                .columns(vec!["ch".into(), "gain".into()])
                .rows(vec![vec!["CH01".into(), "12".into()], vec!["CH02".into(), "6".into()]])
                .edit("edit {cell}")
                .invalid("numbers only")
                .on_change(move |e: &ely_nsh_shadcn::EditableTableEvent| said.set(format!("{e:?}"))),
        )
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_number_saves_and_a_word_is_refused() {
    let (mut app, _) = start::<Probe>();
    app.press("label:edit CH02 gain").unwrap();
    assert!(app.settle(), "the app never settled");
    app.type_text("label:edit CH02 gain", "9\n").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:Change(1, 1, \"9\")"), "{:?}", app.screen().texts());
    app.press("label:edit CH01 gain").unwrap();
    assert!(app.settle());
    app.type_text("label:edit CH01 gain", "x\n").unwrap();
    assert!(app.settle());
    assert!(app.shows("12") && app.shows("said:Change(1, 1, \"9\")"), "{:?}", app.screen().texts());
}
