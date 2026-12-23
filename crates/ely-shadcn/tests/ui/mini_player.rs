//! 0233 MiniPlayer: the play key and the art report; the close key drops it out, then reports.

use ely_nsh_shadcn::{MiniPlayerVariant, mini_player};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(mini_player().title("take").progress(0.4).labels(names("play pause open shut")).on_play(move |p: &bool| said.set(format!("play {p}"))).on_expand(move || said.set("expand".into())).on_close(move || said.set("close".into())))
        .child(mini_player().title("card").labels(names("go stop grow drop")).variant(MiniPlayerVariant::Card))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn keys_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("TAKE"), "{:?}", app.screen().texts());
    app.press("label:play").unwrap();
    assert!(app.shows("said:play true"));
    app.press("label:open").unwrap();
    assert!(app.shows("said:expand"));
    app.press("label:shut").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:close"), "{:?}", app.screen().texts());
}
