//! 0024 InlineEdit: a press opens a field; Return saves, Escape keeps the old text, and both give the focus back; disabled, it stays text.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::inline_edit;
use nsh_core::{prelude::*, time::Clock};

use crate::{start, start_desktop, start_on};

#[component]
fn Probe() -> impl IntoElement {
    let (saved, cancels) = (signal(String::new()), signal(0));
    view()
        .child(
            inline_edit()
                .value("BENCH-04")
                .label("edit bench")
                .on_commit(move |t: &String| saved.set(t.clone()))
                .on_cancel(move || cancels.update(|n| *n += 1)),
        )
        .child(inline_edit().label("edit note").placeholder("add a note").disabled(true))
        .child(text(move || format!("saved:{} cancels:{}", saved.get(), cancels.get())))
}

#[test]
fn return_saves_and_escape_cancels() {
    let (mut app, _) = start::<Probe>();
    app.press("label:edit bench").unwrap();
    assert!(app.settle(), "the app never settled");
    app.type_text("label:edit bench", "BENCH-05\n").unwrap();
    assert!(app.settle());
    assert!(app.shows("saved:BENCH-05 cancels:0"));
    assert!(app.shows("BENCH-05"));
    app.press("label:edit bench").unwrap();
    assert!(app.settle());
    app.type_text("label:edit bench", "X").unwrap();
    app.press_key("escape").unwrap();
    assert!(app.settle());
    assert!(app.shows("saved:BENCH-05 cancels:1"));
    assert!(app.shows("BENCH-05"));
}

#[test]
fn the_keyboard_goes_on_from_the_text() {
    let mut app = start_desktop::<Probe>();
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle());
    app.press_key("escape").unwrap();
    assert!(app.settle());
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().input_text("label:edit bench").unwrap(), Some("BENCH-04"), "Return after Escape does not open the field again");
}

#[test]
fn a_disabled_one_stays_text() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("add a note"));
    assert!(app.press("label:edit note").is_err(), "a disabled text takes a press");
}

#[component]
fn Locked() -> impl IntoElement {
    let (locked, said) = (signal(false), signal(String::from("none")));
    set_interval(Duration::from_secs(60), move || locked.set(true));
    view()
        .child(inline_edit().value("a").label("edit").disabled(Prop::bind(move || locked.get())).on_commit(move |t: &String| said.set(t.clone())).on_cancel(move || said.set("cancel".into())))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn disabling_ends_an_edit_and_keeps_the_text() {
    let (mut app, _) = start_on::<Locked>(Clock::manual(SystemTime::UNIX_EPOCH));
    let id = app.screen().press_target("label:edit").unwrap().unwrap();
    let at = app.screen().layout_nodes().into_iter().find(|n| n.id == id).unwrap().bounds.origin.x;
    assert!(at >= px(0.0), "the text's button begins at {at:?}");
    app.press("label:edit").unwrap();
    assert!(app.settle());
    app.type_text("label:edit", "bc").unwrap();
    app.run_for(Duration::from_secs(61)).unwrap();
    assert!(app.settle());
    assert!(app.shows("said:cancel") && app.shows("a"), "{:?}", app.screen().texts());
}
