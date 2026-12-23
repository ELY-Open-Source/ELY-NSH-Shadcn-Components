//! 0296 InfiniteScroll: a failure shows with retry; after retry the end plate shows.

use ely_nsh_shadcn::infinite_scroll;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let (said, error, done) = (signal(String::new()), signal(SharedString::from("could not load")), signal(false));
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            infinite_scroll()
                .label("log")
                .rows(vec!["FRAME #1".into(), "FRAME #2".into()])
                .details(vec!["one".into(), "two".into()])
                .labels(["LOADING", "END OF LOG", "retry"].map(SharedString::from).to_vec())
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
    assert!(app.shows("FRAME #2"), "{:?}", app.screen().texts());
    assert!(app.shows("could not load"), "{:?}", app.screen().texts());
    app.press("text:retry").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:retry"), "{:?}", app.screen().texts());
    assert!(app.shows("END OF LOG"), "{:?}", app.screen().texts());
}
