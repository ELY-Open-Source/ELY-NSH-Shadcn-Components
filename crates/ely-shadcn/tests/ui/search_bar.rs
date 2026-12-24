//! 0131 SearchBar: Return and the button search the chosen scope; a recent search searches itself; the arrow keys move between the scopes.

use ely_nsh_shadcn::{SearchBarEvent, search_bar};
use nsh_core::{platform::Os, prelude::*};

use crate::{blanks, start};

#[component]
fn Probe() -> impl IntoElement {
    let (sent, scopes) = (signal(String::new()), signal(vec![SharedString::from("all"), "logs".into()]));
    view()
        .child(
            search_bar()
                .placeholder("find")
                .scopes(scopes)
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
        .child(text("fewer").focusable(false).on_press(move || scopes.set(vec!["all".into()])).p(px(16.0)))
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
    app.press("go").unwrap();
    assert!(app.settle());
    assert!(app.shows("sent:1:slot 04"), "{:?}", app.screen().texts());
}

#[test]
fn recent_searches_show_while_the_field_is_empty() {
    let (mut app, _) = start::<Probe>();
    let shown = |app: &nsh_testing::Headless| app.screen().layout("text:recent").unwrap().is_some_and(|l| !l.hidden);
    assert!(shown(&app));
    app.type_text("label:find", "rail").unwrap();
    assert!(app.settle());
    assert!(!shown(&app));
    app.submit("label:find").unwrap();
    assert!(app.settle());
    assert!(app.shows("sent:0:rail"), "{:?}", app.screen().texts());
    app.press("label:clear").unwrap();
    assert!(app.settle());
    assert!(shown(&app));
}

#[test]
fn the_arrow_keys_choose_a_scope_and_a_lost_scope_is_the_last() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    for _ in 0..3 {
        app.press_key("tab").unwrap();
        app.press_key("right").unwrap();
        assert!(app.settle());
    }
    assert!(app.screen().selected("label:logs").unwrap());
    app.press("text:fewer").unwrap();
    assert!(app.settle());
    app.press("go").unwrap();
    assert!(app.settle());
    assert!(app.shows("sent:0:"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    let sent = signal(String::new());
    view()
        .child(search_bar().placeholder("find").scopes(vec![SharedString::default(), "logs".into()]).recent(vec!["slot 04".into()]).on_search(move |SearchBarEvent::Search(s, q): &SearchBarEvent| sent.set(format!("{s}:{q}"))))
        .child(text(move || format!("sent:{}", sent.get())))
}

#[test]
fn a_scope_without_a_name_is_never_searched_and_no_control_is_nameless() {
    let (mut app, _) = start::<Bare>();
    assert_eq!((app.screen().count("role:button").unwrap(), blanks(&app)), (1, 0), "only the search before is a button: {:?}", app.screen().texts());
    assert!(app.screen().selected("label:logs").unwrap());
    app.type_text("label:find", "rail").unwrap();
    app.submit("label:find").unwrap();
    assert!(app.settle());
    assert!(app.shows("sent:1:rail"), "{:?}", app.screen().texts());
}
