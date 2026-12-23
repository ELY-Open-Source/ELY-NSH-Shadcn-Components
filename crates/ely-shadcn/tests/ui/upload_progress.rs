//! 0249 UploadProgress: the head counts finished files and the whole share; failed files retry, open ones cancel; each bar reads what its text says.

use ely_nsh_shadcn::{UploadProgressVariant, upload_progress};
use nsh_core::{MountItem, prelude::*};

use crate::{start};

fn names(s: &str) -> Vec<SharedString> {
    s.split(',').map(|w| SharedString::from(w.to_string())).collect()
}

fn labels() -> Vec<SharedString> {
    names("wait,send,done,fail,retry,stop {name},{rate}/s,{eta} left,{n} of {total},B | KB | MB | GB")
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let files = names("a,b,c");
    view()
        .child(upload_progress().label("queue").files(files.clone()).progress(vec![1.0, 0.5, 0.2]).states(vec![2, 1, 3]).rates(vec![0.0, 2048.0, 0.0]).etas(vec![0.0, 75.0, 0.0]).labels(labels()).on_retry(move |i: &u32| said.set(format!("retry {i}"))).on_cancel(move |i: &u32| said.set(format!("cancel {i}"))))
        .child(upload_progress().label("sum").files(files).states(vec![2, 1, 0]).labels(labels()).variant(UploadProgressVariant::Summary))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn retries_and_cancels_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("1 of 3") && app.shows("57%") && app.shows("send · 2.0 KB/s · 01:15 left"), "{:?}", app.screen().texts());
    app.press("text:retry").unwrap();
    assert!(app.shows("said:retry 2"));
    app.press("label:stop b >> nth=0").unwrap();
    assert!(app.shows("said:cancel 1"), "{:?}", app.screen().texts());
}

#[test]
fn a_summary_lists_only_what_failed() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("done 1 · send 1 · wait 1"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().count("label:stop b"), Ok(1), "the summary has no row for a file on its way");
}

#[component]
fn Edges() -> impl IntoElement {
    view()
        .child(upload_progress().label("near").files(names("almost,odd")).progress(vec![0.999, f64::NAN]).states(vec![1, 9]).labels(labels()))
        .child(upload_progress().label("nothing").labels(labels()))
}

#[test]
fn a_share_reads_100_only_once_sent() {
    let (app, seen) = start::<Edges>();
    assert!(app.shows("99%") && !app.shows("100%"), "{:?}", app.screen().texts());
    assert!(app.shows("send") && app.shows("wait"), "no rate or time without one, an unknown state waits: {:?}", app.screen().texts());
    assert!(app.shows("0 of 0") && app.shows("0%"), "{:?}", app.screen().texts());
    let bar = app.screen().id("role:progressbar[almost]").unwrap();
    let heard = seen.lock().unwrap().iter().rev().find_map(|item| match item {
        MountItem::ViewProps { id, props } if *id == bar => props.accessibility.value.clone(),
        _ => None,
    });
    assert_eq!(heard.and_then(|v| v.now), Some(99.0));
}

#[component]
fn Wordless() -> impl IntoElement {
    let endless = || vec![f64::INFINITY; 2];
    let queue = move || upload_progress().files(names("a,b")).states(vec![1, 3]).rates(endless()).etas(endless());
    view().child(queue().label("queue")).child(queue().label("sum").variant(UploadProgressVariant::Summary))
}

#[test]
fn what_has_no_name_is_not_there() {
    let (app, _) = start::<Wordless>();
    assert_eq!(app.screen().count("role:button"), Ok(0));
    assert!(!app.screen().texts().iter().any(|t| t.starts_with(' ')), "a state without its name is not counted: {:?}", app.screen().texts());
}

#[component]
fn Endless() -> impl IntoElement {
    view().child(upload_progress().label("queue").files(names("a")).states(vec![1]).rates(vec![f64::INFINITY]).etas(vec![f64::INFINITY]).labels(labels()))
}

#[test]
fn a_rate_or_time_that_is_no_number_is_not_shown() {
    let (app, _) = start::<Endless>();
    assert!(app.shows("send"), "{:?}", app.screen().texts());
}
