//! 0342 SongArranger: a press selects a block; with a block focused the arrow keys move it.

use ely_nsh_shadcn::song_arranger;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            song_arranger()
                .label("song")
                .sections(vec!["INTRO".into(), "VERSE".into()])
                .tracks(vec!["DRUMS".into()])
                .values(vec![0, 0, 0, 4, 1, 0, 4, 8])
                .labels(vec!["{bars} BARS".into(), "{section} on {track}, bar {bar}".into()])
                .on_select(move |i: &u32| said.set(format!("select {i}")))
                .on_move(move |e: &ely_nsh_shadcn::SongArrangerEvent| {
                    if let ely_nsh_shadcn::SongArrangerEvent::Move(i, b) = e {
                        said.set(format!("move {i} {b}"))
                    }
                }),
        )
}

#[test]
fn select_and_move_blocks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("16 BARS"), "{:?}", app.screen().texts());
    app.press("label:VERSE on DRUMS, bar 5").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:select 1"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:move 0 1"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:INTRO on DRUMS, bar 2").unwrap());
}

#[component]
fn Bare() -> impl IntoElement {
    song_arranger().label("song").sections(vec!["INTRO".into()]).tracks(vec!["DRUMS".into()]).values(vec![0, 0, 0, 4])
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Bare>();
}

#[component]
fn Hostile() -> impl IntoElement {
    song_arranger().label("song").sections(vec!["INTRO".into()]).tracks(vec!["DRUMS".into()]).labels(vec!["{bars}".into(), "{section} {track} {bar}".into()]).values(vec![0, 0, u32::MAX, u32::MAX, 0, 9, 0, 4, 0, 0, 500, u32::MAX])
}

#[test]
fn blocks_past_the_longest_song_or_off_the_tracks_are_left_out() {
    let (app, _) = start::<Hostile>();
    assert!(app.shows("DRUMS") && app.shows("1024"), "{:?}", app.screen().texts());
    assert!(!app.screen().matches("label:INTRO  1").unwrap());
}
