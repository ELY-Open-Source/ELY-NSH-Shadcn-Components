//! 0153 Kanban: a move key steps a card to the next column and reports; the add key reports its column; an empty column says so.

use ely_nsh_shadcn::kanban;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(
            kanban()
                .label("board")
                .columns(vec!["todo".into(), "done".into()])
                .cards(vec!["trim".into()])
                .lanes(vec![0])
                .add("add")
                .shift("move {card} to {column}")
                .empty("no tasks")
                .on_move(move |e: &ely_nsh_shadcn::KanbanEvent| said.set(format!("{e:?}")))
                .on_add(move |c: &u32| said.set(format!("add {c}"))),
        )
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_card_moves_and_add_reports() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("NO TASKS"), "{:?}", app.screen().texts());
    app.press("label:move trim to done").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Move(0, 1)") && app.shows("01"), "{:?}", app.screen().texts());
    app.press("label:move trim to todo").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:Move(0, 0)"), "{:?}", app.screen().texts());
    app.press("ADD >> nth=1").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:add 1"), "{:?}", app.screen().texts());
}
