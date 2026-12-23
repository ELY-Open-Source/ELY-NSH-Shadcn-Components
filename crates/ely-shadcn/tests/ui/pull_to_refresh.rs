//! 0293 PullToRefresh: the time of the last refresh shows; F5 asks for another and the words change while it runs; the spinner alone has no words.

use ely_nsh_shadcn::{PullToRefreshVariant, pull_to_refresh};
use nsh_core::{platform::Os, prelude::*};

use crate::start;

fn feed() -> ely_nsh_shadcn::PullToRefreshElement {
    pull_to_refresh().label("feed").items(vec!["channel 1".into(), "channel 2".into()]).labels(["pull", "release", "refreshing", "updated at {time}"].map(SharedString::from).to_vec())
}

#[component]
fn Probe() -> impl IntoElement {
    let (asked, busy) = (signal(0), signal(false));
    view().child(text(move || format!("asked:{}", asked.get()))).child(feed().loading(move || busy.get()).updated("09:41").on_refresh(move || {
        asked.update(|n| *n += 1);
        busy.set(true);
    }))
}

#[test]
fn f5_asks_once_until_it_is_done() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("updated at 09:41") && app.shows("channel 2") && !app.shows("refreshing"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("f5").unwrap();
    assert!(app.settle());
    assert!(app.shows("asked:1") && app.shows("refreshing"), "{:?}", app.screen().texts());
    app.press_key("f5").unwrap();
    assert!(app.settle());
    assert!(app.shows("asked:1"), "{:?}", app.screen().texts());
}

#[component]
fn Alone() -> impl IntoElement {
    view().child(feed().loading(true).variant(PullToRefreshVariant::Spinner))
}

#[test]
fn the_spinner_alone_has_no_words() {
    let (app, _) = start::<Alone>();
    assert!(!app.shows("refreshing") && !app.shows("pull") && app.shows("channel 1"), "{:?}", app.screen().texts());
}
