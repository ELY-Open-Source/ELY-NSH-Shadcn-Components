//! 0178 Spotlight: typing narrows the results; the down arrow moves the highlight, Return opens it.

use ely_nsh_shadcn::{spotlight};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(spotlight().label("search").placeholder("find").categories(vec!["presets".into(), "channels".into()]).results(vec![vec!["drum bus".into()], vec!["ch 01 drums".into(), "ch 04 keys".into()]]).empty("none for {query}").on_open(move |e: &ely_nsh_shadcn::SpotlightEvent| {
        if let ely_nsh_shadcn::SpotlightEvent::Open(a, b) = e {
            got.set((*a * 10 + *b) as i64);
        }
    })).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:search", "ch").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("down").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("enter").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:11"), "{:?}", app.screen().texts());
    app.type_text("label:search", "zz").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("none for chzz"), "{:?}", app.screen().texts());
}
