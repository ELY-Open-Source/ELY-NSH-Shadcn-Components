//! 0300 OnboardingPager: next walks the pages and turns into start, skip leaves on the last page; a dot goes to its page and no button covers it.

use ely_nsh_shadcn::{OnboardingPagerVariant, onboarding_pager};
use nsh_core::prelude::*;

use crate::start;

fn pager(said: Signal<String>) -> ely_nsh_shadcn::OnboardingPagerElement {
    onboarding_pager()
        .titles(vec!["connect".into(), "check".into(), "ready".into()])
        .bodies(vec!["plug in".into(), "listen".into(), "record".into()])
        .labels(["skip", "next", "start", "page {n} of {total}"].map(SharedString::from).to_vec())
        .on_change(move |i: &u32| said.set(format!("change {i}")))
        .on_skip(move || said.set("skip".into()))
        .on_start(move || said.set("start".into()))
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view().child(text(move || format!("said:{}", said.get()))).child(pager(said))
}

#[test]
fn next_turns_into_start() {
    let (mut app, _) = start::<Probe>();
    app.press("text:skip").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:skip"), "{:?}", app.screen().texts());
    for page in 1..=2 {
        app.press("text:next").unwrap();
        assert!(app.settle());
        assert!(app.shows(&format!("said:change {page}")), "{:?}", app.screen().texts());
    }
    assert!(!app.shows("skip"), "there is nothing left to skip: {:?}", app.screen().texts());
    app.press("text:start").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:start"), "{:?}", app.screen().texts());
}

#[component]
fn Inline() -> impl IntoElement {
    let said = signal(String::new());
    view().child(text(move || format!("said:{}", said.get()))).child(pager(said).variant(OnboardingPagerVariant::Inline).value(9))
}

#[test]
fn a_page_past_the_last_is_the_last_and_a_dot_goes_to_its_own() {
    let (mut app, _) = start::<Inline>();
    assert!(app.shows("start") && !app.shows("skip"), "{:?}", app.screen().texts());
    app.press("label:page 1 of 3").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 0") && app.shows("next") && app.shows("skip"), "{:?}", app.screen().texts());
}

#[component]
fn Tight() -> impl IntoElement {
    let labels = ["skip", "continue", "start", "page {n} of {total}"].map(SharedString::from).to_vec();
    view().child(pager(signal(String::new())).titles(vec!["connect".into(); 4]).labels(labels).variant(OnboardingPagerVariant::Inline))
}

#[test]
fn dots_without_room_between_the_buttons_stand_over_them() {
    let (app, _) = start::<Tight>();
    let at = |selector: &str| app.screen().layout(selector).unwrap().unwrap().bounds;
    let dot = at("role:button[page 4 of 4]");
    for button in ["role:button[skip]", "role:button[continue]"].map(at) {
        assert!(dot.origin.y + dot.size.height <= button.origin.y, "a button covers a dot: {dot:?} {button:?}");
    }
}

#[component]
fn Long() -> impl IntoElement {
    view().child(pager(signal(String::new())).titles(vec!["step".into(); 9]))
}

#[test]
fn more_pages_than_dots_fit_are_told_in_words() {
    let (mut app, _) = start::<Long>();
    assert!(app.shows("page 1 of 9"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().count("role:button[page 2 of 9]").unwrap(), 0);
    app.press("text:next").unwrap();
    assert!(app.settle());
    assert!(app.shows("page 2 of 9"), "{:?}", app.screen().texts());
}
