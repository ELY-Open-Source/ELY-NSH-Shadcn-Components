//! 0296 InfiniteScroll: a failure shows with a button to try again; the foot says when rows load and when there are no more; the end asks for more once.

use ely_nsh_shadcn::{InfiniteScrollVariant, infinite_scroll};
use nsh_core::prelude::*;

use crate::start;

fn log() -> ely_nsh_shadcn::InfiniteScrollElement {
    infinite_scroll().label("log").labels(["loading", "end of log", "retry"].map(SharedString::from).to_vec())
}

#[component]
fn Probe() -> impl IntoElement {
    let (said, error, done) = (signal(String::new()), signal(SharedString::from("could not load")), signal(false));
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            log()
                .rows(vec!["frame 1".into(), "frame 2".into()])
                .details(vec!["one".into()])
                .error(move || error.get())
                .done(move || done.get())
                .on_retry(move || {
                    said.set("retry".into());
                    error.set(SharedString::default());
                    done.set(true);
                }),
        )
}

#[test]
fn retry_clears_the_failure() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("frame 2") && app.shows("could not load"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:frame 1 one").unwrap() && app.screen().matches("label:frame 2").unwrap());
    app.press("text:retry").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:retry") && app.shows("end of log") && !app.shows("could not load"), "{:?}", app.screen().texts());
}

#[component]
fn Growing() -> impl IntoElement {
    let (rows, asked, loading) = (signal(vec![SharedString::from("frame 1")]), signal(0), signal(false));
    view()
        .child(text(move || format!("asked:{}", asked.get())))
        .child(log().rows(rows).loading(loading).variant(InfiniteScrollVariant::Numbered).on_more(move || {
            asked.update(|n| *n += 1);
            loading.set(true);
        }))
}

#[test]
fn it_asks_once_while_rows_load() {
    let (mut app, _) = start::<Growing>();
    assert!(app.settle());
    assert!(app.shows("asked:1") && app.shows("loading") && app.shows("1"), "{:?}", app.screen().texts());
}
