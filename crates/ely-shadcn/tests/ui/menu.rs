//! 0167 Menu: the button opens the rows; choosing one reports its group and index; a disabled one stays; groups need no headings.

use ely_nsh_shadcn::{MenuEvent, MenuVariant, menu};
use nsh_core::prelude::*;

use crate::{past_edges, start};

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(menu().label("actions").trigger("strip").groups(vec!["preset".into(), "channel".into()]).items(vec![vec!["save".into(), "copy".into()], vec!["lock".into()]]).on_select(move |e: &MenuEvent| {
        let MenuEvent::Select(a, b) = e;
        got.set((*a * 10 + *b) as i64);
    })).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:actions").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:lock").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:10"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    let got = signal(-1_i64);
    view()
        .child(
            menu()
                .label("actions")
                .trigger("more")
                .items(vec![vec!["save".into()], vec![], vec!["wipe".into(), "send".into()]])
                .shortcuts(vec![vec!["⌘S".into()]])
                .disabled(vec!["wipe".into()])
                .danger(vec!["wipe".into()])
                .on_select(move |e: &MenuEvent| {
                    let MenuEvent::Select(a, b) = e;
                    got.set((*a * 10 + *b) as i64);
                }),
        )
        .child(text(move || format!("got:{}", got.get())))
}

#[test]
fn groups_without_headings_show_and_a_disabled_action_is_not_chosen() {
    let (mut app, seen) = start::<Bare>();
    app.press("label:actions").unwrap();
    assert!(app.settle());
    assert!(app.shows("⌘S") && app.shows("send"), "{:?}", app.screen().texts());
    assert_eq!(past_edges(&app, &seen.lock().unwrap()), Vec::<String>::new());
    assert!(!app.screen().enabled("label:wipe").unwrap());
    let _ = app.press("label:wipe");
    assert!(app.settle());
    assert!(app.shows("got:-1"), "{:?}", app.screen().texts());
    app.press("label:send").unwrap();
    assert!(app.settle());
    assert!(app.shows("got:21"), "{:?}", app.screen().texts());
}

#[component]
fn Area() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(menu().label("actions").trigger("hold here").items(vec![vec!["save".into()]]).variant(MenuVariant::Context).on_select(move |_: &MenuEvent| got.set(1))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn a_held_finger_on_the_area_opens_it() {
    let (mut app, _) = start::<Area>();
    app.long_press("label:actions").unwrap();
    assert!(app.settle());
    app.press("label:save").unwrap();
    assert!(app.settle());
    assert!(app.shows("got:1"), "{:?}", app.screen().texts());
}
