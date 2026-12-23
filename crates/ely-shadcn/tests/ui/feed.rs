//! 0152 Feed: posts list by author; the new-posts key and the more key report.

use ely_nsh_shadcn::feed;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(
            feed()
                .label("posts")
                .authors(vec!["mira".into()])
                .posts(vec!["bench 4 calibrated".into()])
                .times(vec!["2m".into()])
                .more("more")
                .fresh("{n} new")
                .unread(3)
                .on_reveal(move || said.update(|s| s.push('r')))
                .on_more(move || said.update(|s| s.push('m'))),
        )
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn keys_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("bench 4 calibrated"), "{:?}", app.screen().texts());
    app.press("3 new").unwrap();
    app.press("more").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:rm"), "{:?}", app.screen().texts());
}
