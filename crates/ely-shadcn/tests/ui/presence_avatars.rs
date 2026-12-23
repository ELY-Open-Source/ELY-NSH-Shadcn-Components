//! 0276 PresenceAvatars: the count opens the rest; a press picks a person.

use ely_nsh_shadcn::presence_avatars;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            presence_avatars()
                .label("here")
                .names(vec!["ada".into(), "bo".into(), "cy".into(), "di".into(), "ed".into()])
                .statuses(vec![0, 2, 1, 0, 3])
                .labels(vec!["online".into(), "away".into(), "busy".into(), "offline".into(), "+{n}".into(), "{n} more".into()])
                .max(3u32)
                .on_select(move |i: &u32| said.set(i.to_string())),
        )
}

#[test]
fn the_count_opens_the_rest_and_a_face_picks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(!app.screen().matches("label:ed, offline").unwrap());
    app.press("label:2 more").unwrap();
    assert!(app.settle());
    app.press("label:ed, offline").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:4"), "{:?}", app.screen().texts());
}

#[component]
fn Unknown() -> impl IntoElement {
    let words = || vec!["online".into(), "away".into(), "busy".into(), "offline".into(), "+{n}".into(), "{n} more".into()];
    view()
        .child(presence_avatars().label("odd").names(vec!["ada".into(), "bo".into()]).statuses(vec![3, 9]).labels(words()))
        .child(presence_avatars().label("many").names((0..12).map(|i| SharedString::from(format!("p{i}"))).collect::<Vec<_>>()).labels(words()).max(40u32))
}

#[test]
fn a_crowd_wraps_and_no_target_lies_under_the_next() {
    let (app, _) = start::<Unknown>();
    assert!(app.screen().matches("label:bo, offline").unwrap());
    let at = |i: usize| app.screen().layout(&format!("label:p{i}, online")).unwrap().unwrap().bounds;
    let step = at(1).origin.x - at(0).origin.x;
    assert!(step >= ely_nsh_shadcn::tokens::size::TOUCH_MIN, "{step:?}");
    assert!(at(11).origin.y > at(0).origin.y, "twelve wrap on a phone");
}
