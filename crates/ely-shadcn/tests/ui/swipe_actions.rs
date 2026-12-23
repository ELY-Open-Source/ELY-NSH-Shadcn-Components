//! 0294 SwipeActions: a long drag left deletes a row; the deleted note brings it back.

use ely_nsh_shadcn::swipe_actions;
use nsh_core::prelude::*;
use nsh_testing::DragOptions;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            swipe_actions()
                .label("takes")
                .titles(vec!["TAKE 01".into(), "TAKE 02".into()])
                .details(vec!["drums".into(), "bass".into()])
                .labels(["PIN", "EXPORT", "DELETE", "Deleted {title}.", "UNDO"].map(SharedString::from).to_vec())
                .on_delete(move |i: &u32| said.set(format!("delete {i}")))
                .on_undo(move |i: &u32| said.set(format!("undo {i}"))),
        )
}

#[test]
fn delete_then_undo_brings_the_row_back() {
    let (mut app, _) = start::<Probe>();
    app.drag("label:TAKE 02 bass", point(px(-300.0), px(0.0)), DragOptions::default()).unwrap();
    assert!(app.settle());
    assert!(app.shows("said:delete 1"), "{:?}", app.screen().texts());
    assert!(app.shows("Deleted TAKE 02."), "{:?}", app.screen().texts());
    app.press("text:UNDO").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:undo 1"), "{:?}", app.screen().texts());
    assert!(app.shows("bass"), "{:?}", app.screen().texts());
}
