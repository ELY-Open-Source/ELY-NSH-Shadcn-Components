//! 0294 SwipeActions: a long drag left deletes a row and the note brings it back; the arrow keys open a row; a new list starts over.

use ely_nsh_shadcn::swipe_actions;
use nsh_core::{platform::Os, prelude::*};
use nsh_testing::DragOptions;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let (said, titles) = (signal(String::new()), signal(vec![SharedString::from("take 1"), "take 2".into()]));
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            swipe_actions()
                .label("takes")
                .titles(titles)
                .details(vec!["drums".into(), "bass".into()])
                .labels(["pin", "export", "delete", "deleted {title}", "undo"].map(SharedString::from).to_vec())
                .on_pin(move |i: &u32| said.set(format!("pin {i}")))
                .on_export(move |i: &u32| said.set(format!("export {i}")))
                .on_delete(move |i: &u32| said.set(format!("delete {i}")))
                .on_undo(move |i: &u32| said.set(format!("undo {i}"))),
        )
        .child(text("shorter").focusable(false).on_press(move || titles.set(vec!["take 2".into()])).p(px(16.0)))
}

#[test]
fn delete_then_undo_brings_the_row_back() {
    let (mut app, _) = start::<Probe>();
    app.drag("label:take 2 bass", point(px(-300.0), px(0.0)), DragOptions::default()).unwrap();
    assert!(app.settle());
    assert!(app.shows("said:delete 1") && app.shows("deleted take 2") && !app.shows("bass"), "{:?}", app.screen().texts());
    app.press("text:undo").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:undo 1") && app.shows("bass") && !app.shows("deleted take 2"), "{:?}", app.screen().texts());
}

#[test]
fn a_short_drag_opens_a_rows_actions() {
    let (mut app, _) = start::<Probe>();
    app.drag("label:take 1 drums", point(px(-90.0), px(0.0)), DragOptions::default()).unwrap();
    assert!(app.settle());
    app.press("label:export take 1").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:export 0"), "{:?}", app.screen().texts());
    app.drag("label:take 1 drums", point(px(60.0), px(0.0)), DragOptions::default()).unwrap();
    assert!(app.settle());
    app.press("label:pin take 1").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:pin 0"), "{:?}", app.screen().texts());
}

#[test]
fn delete_on_a_focused_row_deletes_it() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("left").unwrap();
    app.press_key("escape").unwrap();
    app.press_key("delete").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:delete 0") && !app.shows("drums"), "{:?}", app.screen().texts());
}

#[test]
fn a_new_list_hides_none_of_its_rows() {
    let (mut app, _) = start::<Probe>();
    app.drag("label:take 1 drums", point(px(-300.0), px(0.0)), DragOptions::default()).unwrap();
    assert!(app.settle());
    app.press("text:shorter").unwrap();
    assert!(app.settle());
    assert!(app.shows("take 2") && !app.shows("deleted take 2"), "the app took the row out as well, and the next one went with it: {:?}", app.screen().texts());
}

#[component]
fn Relabeled() -> impl IntoElement {
    let labels = signal(vec![SharedString::from("pin")]);
    view()
        .child(swipe_actions().label("takes").titles(vec!["take 1".into()]).details(vec!["drums".into()]).labels(labels))
        .child(text("all").focusable(false).on_press(move || labels.set(["pin", "export", "delete", "deleted {title}", "undo"].map(SharedString::from).to_vec())).p(px(16.0)))
}

#[test]
fn a_row_travels_as_far_as_the_actions_it_has_now() {
    let (mut app, seen) = start::<Relabeled>();
    let bound = |seen: &crate::Seen| seen.lock().unwrap().iter().filter(|item| matches!(item, nsh_core::MountItem::AnimationBindings { bindings, .. } if bindings.iter().any(|(prop, _)| matches!(prop, nsh_core::animation::AnimationProp::Transform(_))))).count();
    let before = bound(&seen);
    app.press("text:all").unwrap();
    assert!(app.settle());
    assert!(bound(&seen) > before, "the row still stops where it had no actions on that side");
}
