//! 0342 SongArranger: a press selects a block; with a block focused the arrow keys move it.

use std::sync::atomic::{AtomicBool, Ordering};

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

#[component]
fn Cleared() -> impl IntoElement {
    let (said, none) = (signal(String::new()), signal(false));
    on_key_with("c", KeyOptions::default(), move |_| none.set(true));
    let tracks = move || if none.get() { vec![] } else { vec!["DRUMS".into()] };
    let song = song_arranger().label("song").sections(vec!["INTRO".into()]).tracks(tracks).values(vec![0, 0, 0, 32]).on_move(move |e: &ely_nsh_shadcn::SongArrangerEvent| said.set(format!("{e:?}")));
    view().child(text(move || format!("said:{}", said.get()))).child(song)
}

/// Whether the arranger's code panicked; NSH only logs a panic in a key's handler.
static PANICKED: AtomicBool = AtomicBool::new(false);

#[test]
fn the_arrows_move_no_block_whose_track_is_gone() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if info.location().is_some_and(|at| at.file().ends_with("song_arranger.rs") && at.file().contains("styled")) {
            PANICKED.store(true, Ordering::SeqCst);
        }
        hook(info);
    }));
    let (mut app, _) = start::<Cleared>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    assert!(app.shows("DRUMS"), "{:?}", app.screen().texts());
    app.press_key("c").unwrap();
    assert!(app.settle() && !app.shows("DRUMS"), "{:?}", app.screen().texts());
    for key in ["right", "left"] {
        app.press_key(key).unwrap();
        assert!(app.settle());
        assert!(!PANICKED.load(Ordering::SeqCst) && app.shows("said:"), "{key}: {:?}", app.screen().texts());
    }
    drop(std::panic::take_hook());
}
