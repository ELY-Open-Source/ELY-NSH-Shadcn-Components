//! 0174 MegaMenu: a name opens its panel; a link reports its column and index.

use ely_nsh_shadcn::{mega_menu};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(mega_menu().label("site").triggers(vec!["hardware".into(), "tools".into()]).columns(vec![vec!["analog".into(), "digital".into()], vec!["docs".into()]]).links(vec![vec!["preamps".into()], vec!["adat".into(), "clock".into()], vec!["pinout".into()]]).on_open(move |e: &ely_nsh_shadcn::MegaMenuEvent| {
        if let ely_nsh_shadcn::MegaMenuEvent::Open(a, b) = e {
            got.set((*a * 10 + *b) as i64);
        }
    })).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:hardware").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:clock").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:11"), "{:?}", app.screen().texts());
}
