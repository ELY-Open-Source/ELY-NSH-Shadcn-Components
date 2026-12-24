//! 0272 ConversationList: the search narrows the rows, a press opens one, no match says so.

use ely_nsh_shadcn::conversation_list;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            conversation_list()
                .label("inbox")
                .names(vec!["rack".into(), "firmware".into(), "acoustics".into()])
                .previews(vec!["clear a1".into(), "checksum ok".into(), "sweep up".into()])
                .times(vec!["09:51".into(), "09:14".into(), "08:40".into()])
                .unread(vec![3, 0, 1])
                .marks(vec![1, 0, 2])
                .labels(vec!["search".into(), "pinned".into(), "muted".into(), "{n} unread".into(), "nothing".into()])
                .on_select(move |i: &u32| said.set(i.to_string())),
        )
}

#[test]
fn search_narrows_and_a_press_opens() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("pinned"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:acoustics, sweep up, 08:40, 1 unread, muted").unwrap());
    app.type_text("label:search", "sweep").unwrap();
    assert!(app.settle());
    assert!(!app.screen().matches("label:rack, clear a1, 09:51, 3 unread").unwrap());
    app.press("label:acoustics, sweep up, 08:40, 1 unread, muted").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:2"), "{:?}", app.screen().texts());
}

#[test]
fn no_match_says_so() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:search", "zzqx").unwrap();
    assert!(app.settle());
    assert!(app.shows("nothing"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    conversation_list().label("inbox").names(vec!["rack".into()])
}

#[test]
fn a_search_field_without_a_name_is_not_there() {
    let (app, _) = start::<Bare>();
    assert!(app.shows("rack"));
    assert!(!app.screen().layout_nodes().iter().any(|n| n.kind == nsh_core::ViewKind::Input));
}
