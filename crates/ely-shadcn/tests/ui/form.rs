//! 0121 Form: the buttons report submit and reset and stay put while it is sent, a failed submit's message shows with its mark, and its controls stay elements of their own.

use ely_nsh_shadcn::form;
use nsh_core::{AccessibilityRole, MountItem, ViewKind, prelude::*};

use crate::{blanks, start};

#[component]
fn Probe() -> impl IntoElement {
    let (sent, reset) = (signal(0), signal(0));
    view()
        .child(form().title("preset").submit("save").reset("reset").message("write failed").invalid(true).child(text("fields")).on_submit(move || sent.update(|n| *n += 1)).on_reset(move || reset.update(|n| *n += 1)))
        .child(text(move || format!("sent:{} reset:{}", sent.get(), reset.get())))
}

#[test]
fn buttons_report_and_the_message_shows() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("role:region[preset]").unwrap());
    assert!(app.shows("fields") && app.shows("write failed"), "{:?}", app.screen().texts());
    app.press("save").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("reset").unwrap();
    assert!(app.settle());
    assert!(app.shows("sent:1 reset:1"), "{:?}", app.screen().texts());
}

#[test]
fn screen_readers_reach_what_is_in_the_form() {
    let (_, seen) = start::<Probe>();
    let whole = seen.lock().unwrap().iter().any(|item| matches!(item, MountItem::ViewProps { props, .. } if props.accessibility.role == AccessibilityRole::Region && props.accessibility.accessible == Some(true)));
    assert!(!whole, "the form is one element: its fields and buttons are read as its label");
}

#[component]
fn Note() -> impl IntoElement {
    view().child(form().title("preset").submit("save").message("a note").child(text("fields")))
}

#[test]
fn only_a_failure_carries_a_mark() {
    let marks = |app: &nsh_testing::Headless| app.screen().layout_nodes().iter().filter(|n| n.kind == ViewKind::Canvas).count();
    assert_eq!((marks(&start::<Probe>().0), marks(&start::<Note>().0)), (1, 0));
}

#[component]
fn Busy() -> impl IntoElement {
    view().child(form().title("preset").submit("save").message("saving").loading(true).child(text("fields")))
}

#[test]
fn a_form_being_sent_takes_no_second_submit() {
    let (app, _) = start::<Busy>();
    assert!(!app.screen().enabled("label:save").unwrap());
    assert!(app.screen().accessibility_state("label:save").unwrap().busy);
}

#[component]
fn Sent() -> impl IntoElement {
    let (width, sending) = (signal(240.0_f32), signal(false));
    view()
        .child(text("wider").focusable(false).on_press(move || width.update(|w| *w += 10.0)).p(px(16.0)))
        .child(text("send").focusable(false).on_press(move || sending.update(|s| *s = !*s)).p(px(16.0)))
        .child(view().w(move || px(width.get())).child(form().title("preset").submit("save").reset("reset").message("a note").loading(sending).child(text("fields"))))
}

#[test]
fn sending_never_moves_the_buttons_to_another_line() {
    let (mut app, _) = start::<Sent>();
    let place = |app: &nsh_testing::Headless| app.screen().layout("label:save").unwrap().unwrap().bounds.origin.y;
    let mut places = vec![];
    for _ in 0..15 {
        let still = place(&app);
        app.press("text:send").unwrap();
        assert!(app.settle());
        assert_eq!(place(&app), still, "the button left its line, {} widths in", places.len());
        places.push(still);
        app.press("text:send").unwrap();
        app.press("text:wider").unwrap();
        assert!(app.settle());
    }
    assert!(places.first() > places.last(), "the widths reach both layouts: {places:?}");
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(form().title("preset").message("a note").child(text("fields")))
}

#[test]
fn without_a_label_there_is_no_submit_button() {
    let (app, _) = start::<Bare>();
    assert_eq!((app.screen().count("role:button").unwrap(), blanks(&app)), (0, 0), "{:?}", app.screen().texts());
}
