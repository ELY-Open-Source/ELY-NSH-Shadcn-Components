//! 0274 CommentThread: replies past two fold behind a count; a reply is reported; resolve folds the thread.

use ely_nsh_shadcn::comment_thread;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            comment_thread()
                .label("review")
                .authors(vec!["ada".into(), "bo".into(), "cy".into(), "di".into(), "ed".into()])
                .comments(vec!["c0".into(), "c1".into(), "c2".into(), "c3".into(), "c4".into()])
                .times(vec!["t0".into(), "t1".into(), "t2".into(), "t3".into(), "t4".into()])
                .labels(vec!["reply".into(), "resolve".into(), "resolved".into(), "reopen".into(), "add a reply".into(), "{n} more".into()])
                .on_reply(move |r: &String| said.set(format!("reply {r}")))
                .on_resolve(move || said.set("resolve".into())),
        )
}

#[test]
fn folded_replies_unroll() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(!app.screen().matches("label:bo, t1: c1").unwrap());
    app.press("text:2 more").unwrap();
    assert!(app.settle());
    assert!(app.screen().matches("label:bo, t1: c1").unwrap());
}

#[test]
fn reply_and_resolve_report() {
    let (mut app, _) = start::<Probe>();
    app.press("text:reply").unwrap();
    assert!(app.settle());
    app.type_text("label:add a reply", "looks good").unwrap();
    app.press("text:reply").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:reply looks good"), "{:?}", app.screen().texts());
    app.press("text:resolve").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:resolve"), "{:?}", app.screen().texts());
    assert!(app.shows("resolved"), "{:?}", app.screen().texts());
}

#[component]
fn Wordless() -> impl IntoElement {
    view()
        .child(comment_thread().label("empty"))
        .child(comment_thread().label("long").authors(vec!["ada".into(); 5]).comments(["c0", "c1", "c2", "c3", "c4"].map(SharedString::from).to_vec()))
}

#[test]
fn without_a_word_to_unfold_them_every_reply_shows_and_no_comment_draws_nothing() {
    let (app, _) = start::<Wordless>();
    assert!(app.screen().matches("label:ada: c1").unwrap(), "{:?}", app.screen().texts());
    assert_eq!(app.screen().count("role:image"), Ok(5));
}
