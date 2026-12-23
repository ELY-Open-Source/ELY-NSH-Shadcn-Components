//! 0131 SearchBar: Return and the key search the chosen scope; a recent search searches itself.

use ely_nsh_shadcn::{SearchBarEvent, search_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let sent = signal(String::new());
    view()
        .child(
            search_bar()
                .placeholder("find")
                .scopes(vec!["all".into(), "logs".into()])
                .scope_label("scope")
                .submit("go")
                .recent_heading("recent")
                .recent(vec!["slot 04".into()])
                .clear("clear")
                .on_search(move |e: &SearchBarEvent| {
                    let SearchBarEvent::Search(s, q) = e;
                    sent.set(format!("{s}:{q}"));
                }),
        )
        .child(text(move || format!("sent:{}", sent.get())))
}

#[test]
fn searches_by_scope() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("role:tablist[scope]").unwrap());
    app.press("label:slot 04").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("sent:0:slot 04"), "{:?}", app.screen().texts());
    app.press("label:logs").unwrap();
    app.press("GO").unwrap();
    assert!(app.settle());
    assert!(app.shows("sent:1:slot 04"), "{:?}", app.screen().texts());
}
