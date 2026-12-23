//! 0234 Playlist: the count and total length head the list; a press chooses a track and the current one says so.

use ely_nsh_shadcn::{PlaylistVariant, playlist};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(playlist().label("queue").tracks(names("a b c")).durations(names("01:30 02:00 02:00")).playing(true).count("{n} tracks").current_label("now").on_select(move |i: &u32| said.set(format!("pick {i}"))))
        .child(playlist().label("blocks").tracks(names("x")).variant(PlaylistVariant::Blocks))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_press_chooses_a_track() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("3 tracks") && app.shows("05:30"), "{:?}", app.screen().texts());
    app.press("label:b").unwrap();
    assert!(app.shows("said:pick 1"));
    app.press("label:b, now").unwrap();
    assert!(app.shows("said:pick 1"), "{:?}", app.screen().texts());
}
