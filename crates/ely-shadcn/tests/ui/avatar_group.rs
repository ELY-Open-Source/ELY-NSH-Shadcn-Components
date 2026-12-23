//! 0089 AvatarGroup: past the most it counts the rest; screen readers hear the shown names and the count; where the space is narrow fewer show; a press reports.

use ely_nsh_shadcn::avatar_group;
use nsh_core::prelude::*;

use crate::start;

fn names() -> Vec<SharedString> {
    vec!["ada lin".into(), "bo chen".into(), "cy dee".into(), "di eve".into()]
}

#[component]
fn Probe() -> impl IntoElement {
    let presses = signal(0);
    view()
        .child(avatar_group().names(names()).max(2).label("ops").overflow("+{n}").more("{n} more").on_press(move || presses.update(|n| *n += 1)))
        .child(text(move || format!("presses:{}", presses.get())))
}

#[test]
fn counts_the_rest() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("+2") && app.shows("AL") && !app.shows("CD"), "{:?}", app.screen().texts());
    app.press("label:ops: ada lin, bo chen, 2 more").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("presses:1"), "{:?}", app.screen().texts());
}

#[component]
fn Narrow() -> impl IntoElement {
    view()
        .child(view().w(px(100.0)).child(avatar_group().names(names()).label("tight").overflow("+{n}").more("{n} more")))
        .child(avatar_group().names(names()).label("all").overflow("+{n}").more("{n} more"))
        .child(avatar_group().names(Vec::new()).label("nobody"))
        .child(avatar_group().names(vec!["ada lin".into()]))
}

#[test]
fn what_does_not_fit_is_counted() {
    let (app, _) = start::<Narrow>();
    assert!(app.screen().matches("label:tight: ada lin, bo chen, 2 more").unwrap(), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:all: ada lin, bo chen, cy dee, di eve").unwrap(), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:ada lin").unwrap(), "a group without a label is its people: {:?}", app.screen().texts());
    assert!(!app.screen().matches("label:nobody").unwrap(), "a group without people takes no room");
    let group = app.screen().layout("label:tight: ada lin, bo chen, 2 more").unwrap().unwrap().bounds;
    assert!(group.size.width <= px(100.0), "{group:?}");
}

#[component]
fn Leaving() -> impl IntoElement {
    let people = signal(names());
    let leave = move || people.set(vec!["ada lin".into()]);
    let group = move || view().w(px(100.0)).child(avatar_group().names(people).label("tight").overflow("+{n}").more("{n} more").on_press(leave));
    view().child(catch_error(group, |error, _| text(format!("failed: {}", error.message))))
}

#[test]
fn a_tight_group_follows_a_shorter_list() {
    let (mut app, _) = start::<Leaving>();
    app.press("label:tight: ada lin, bo chen, 2 more").unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(app.screen().texts(), ["AL"]);
    assert!(app.screen().matches("label:tight: ada lin").unwrap());
}
