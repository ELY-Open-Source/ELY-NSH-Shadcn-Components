//! 0300 OnboardingPager: next walks the pages and turns into start; skip reports.

use ely_nsh_shadcn::onboarding_pager;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            onboarding_pager()
                .titles(vec!["CONNECT".into(), "READY".into()])
                .bodies(vec!["plug in".into(), "record".into()])
                .labels(["SKIP", "NEXT", "START", "page {n} of {total}"].map(SharedString::from).to_vec())
                .on_change(move |i: &u32| said.set(format!("change {i}")))
                .on_skip(move || said.set("skip".into()))
                .on_start(move || said.set("start".into())),
        )
}

#[test]
fn next_turns_into_start() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SKIP").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:skip"), "{:?}", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 1"), "{:?}", app.screen().texts());
    app.press("text:START").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:start"), "{:?}", app.screen().texts());
}
