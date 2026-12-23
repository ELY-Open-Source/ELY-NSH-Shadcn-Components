//! 0111 Breadcrumb: a press on a level reports it; the last is the current page; a narrow path folds its middle until the fold button opens it.

use ely_nsh_shadcn::breadcrumb;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let went = signal(-1_i64);
    let path = vec!["root".into(), "rack".into(), "unit".into(), "channel".into(), "eq".into()];
    view()
        .w(px(300.0))
        .child(breadcrumb().items(path).label("trail").expand("show levels").on_navigate(move |i: &u32| went.set(*i as i64)))
        .child(text(move || format!("went:{}", went.get())))
}

#[test]
fn folds_opens_and_reports() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("role:navigation[trail]").unwrap());
    assert!(!app.shows("rack") && app.shows("channel"), "{:?}", app.screen().texts());
    app.press("label:show levels").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("rack"), "{:?}", app.screen().texts());
    app.press("label:rack").unwrap();
    assert!(app.settle());
    assert!(app.shows("went:1"), "{:?}", app.screen().texts());
    app.press("label:eq").unwrap();
    assert!(app.settle());
    assert!(app.shows("went:1"), "the current page reports nothing: {:?}", app.screen().texts());
}
