//! 0279 ActivityLog: a filter keeps its kind; no match says so; load earlier reports.

use ely_nsh_shadcn::activity_log;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            activity_log()
                .label("log")
                .actors(vec!["ada".into(), "sys".into()])
                .actions(vec!["trimmed ch 3".into(), "locked clock".into()])
                .kinds(vec!["edits".into(), "system".into()])
                .times(vec!["09:50".into(), "09:44".into()])
                .labels(vec!["all".into(), "edits".into(), "comments".into(), "system".into(), "earlier".into(), "nothing".into()])
                .on_earlier(move || said.set("earlier".into())),
        )
}

#[test]
fn filters_keep_their_kind() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.screen().matches("label:09:44 sys locked clock, system").unwrap());
    app.press("text:edits").unwrap();
    assert!(app.settle());
    assert!(!app.screen().matches("label:09:44 sys locked clock, system").unwrap());
    assert!(app.screen().matches("label:09:50 ada trimmed ch 3, edits").unwrap());
    app.press("text:comments").unwrap();
    assert!(app.settle());
    assert!(app.shows("nothing"), "{:?}", app.screen().texts());
    app.press("text:earlier").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:earlier"), "{:?}", app.screen().texts());
}

#[component]
fn Gaps() -> impl IntoElement {
    let said = signal(-1_i64);
    view().child(text(move || format!("said:{}", said.get()))).child(
        activity_log()
            .label("log")
            .actors(vec!["ada".into(), "sys".into()])
            .actions(vec!["trimmed".into(), "locked".into()])
            .kinds(vec!["".into(), "system".into()])
            .labels(vec!["all".into(), "edits".into(), "".into(), "system".into(), "".into(), "nothing".into()])
            .on_filter(move |f: &u32| said.set(*f as i64)),
    )
}

#[test]
fn a_filter_left_out_does_not_move_the_others_and_an_entry_needs_no_kind() {
    let (mut app, _) = start::<Gaps>();
    assert!(app.screen().matches("label:ada trimmed").unwrap(), "{:?}", app.screen().texts());
    app.press("role:radio[system]").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:3") && app.shows("locked") && !app.shows("trimmed"), "{:?}", app.screen().texts());
}
