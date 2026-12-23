//! 0293 PullToRefresh: the synced time shows; F5 asks for a sync and the syncing call shows while it runs.

use ely_nsh_shadcn::pull_to_refresh;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let (said, busy) = (signal(String::new()), signal(false));
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            pull_to_refresh()
                .label("feed")
                .items(vec!["CH 01".into(), "CH 02".into()])
                .labels(["PULL", "RELEASE", "SYNCING", "SYNCED AT {time}"].map(SharedString::from).to_vec())
                .loading(move || busy.get())
                .updated("09:41")
                .on_refresh(move || {
                    said.set("refresh".into());
                    busy.set(true);
                }),
        )
}

#[test]
fn f5_starts_a_sync() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("SYNCED AT 09:41"), "{:?}", app.screen().texts());
    assert!(app.shows("CH 02"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("f5").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:refresh"), "{:?}", app.screen().texts());
    assert!(app.shows("SYNCING"), "{:?}", app.screen().texts());
}
