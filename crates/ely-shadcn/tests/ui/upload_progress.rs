//! 0249 UploadProgress: the head counts finished files and the whole share; failed files retry, open ones cancel.

use ely_nsh_shadcn::{UploadProgressVariant, upload_progress};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(',').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let labels = names("wait,send,done,fail,retry,stop {name},{rate}/s,{eta} left,{n} of {total},B | KB | MB | GB");
    let files = names("a,b,c");
    view()
        .child(upload_progress().label("queue").files(files.clone()).progress(vec![1.0, 0.5, 0.2]).states(vec![2, 1, 3]).rates(vec![0.0, 2048.0, 0.0]).etas(vec![0.0, 75.0, 0.0]).labels(labels.clone()).on_retry(move |i: &u32| said.set(format!("retry {i}"))).on_cancel(move |i: &u32| said.set(format!("cancel {i}"))))
        .child(upload_progress().label("sum").files(files).states(vec![2, 1, 0]).labels(labels).variant(UploadProgressVariant::Summary))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn retries_and_cancels_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("1 of 3") && app.shows("057%") && app.shows("2.0 KB/s  01:15 left"), "{:?}", app.screen().texts());
    app.press("text:retry").unwrap();
    assert!(app.shows("said:retry 2"));
    app.press("label:stop b >> nth=0").unwrap();
    assert!(app.shows("said:cancel 1"), "{:?}", app.screen().texts());
}
