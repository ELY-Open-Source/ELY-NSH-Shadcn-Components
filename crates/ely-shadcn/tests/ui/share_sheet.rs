//! 0277 ShareSheet: a target reports its index, the link copies, access changes report.

use ely_nsh_shadcn::{ShareSheetVariant, share_sheet};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            share_sheet()
                .title("share")
                .targets(vec!["copy link".into(), "email".into(), "message".into()])
                .link("https://x.example/a")
                .labels(vec!["copied".into(), "access".into(), "view".into(), "comment".into(), "edit".into(), "close".into()])
                .variant(ShareSheetVariant::Inline)
                .on_share(move |i: &u32| said.set(format!("share {i}")))
                .on_access(move |i: &u32| said.set(format!("access {i}"))),
        )
}

#[test]
fn targets_copy_and_access_report() {
    let (mut app, _) = start::<Probe>();
    app.press("label:email").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:share 1"), "{:?}", app.screen().texts());
    app.press("text:EDIT").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:access 2"), "{:?}", app.screen().texts());
    app.press("label:copy link").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().clipboard().as_deref(), Some("https://x.example/a"));
    assert!(app.shows("said:share 0"), "{:?}", app.screen().texts());
}
