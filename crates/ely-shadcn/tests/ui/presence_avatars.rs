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
