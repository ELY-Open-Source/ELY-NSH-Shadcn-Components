//! 0332 PianoRoll: Enter erases the note under the cursor and draws where there is none.

use ely_nsh_shadcn::piano_roll;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            piano_roll()
                .label("roll")
                .notes(vec![60, 0, 1])
                .labels(vec!["Note {note} at beat {beat}".into(), "1/16".into(), "TAP GRID".into()])
                .on_add(move |e: &ely_nsh_shadcn::PianoRollEvent| {
                    if let ely_nsh_shadcn::PianoRollEvent::Add(p, s) = e {
                        said.set(format!("add {p} {s}"))
                    }
                })
                .on_remove(move |e: &ely_nsh_shadcn::PianoRollEvent| {
                    if let ely_nsh_shadcn::PianoRollEvent::Remove(p, s) = e {
                        said.set(format!("remove {p} {s}"))
                    }
                })
                .on_move(move |e: &ely_nsh_shadcn::PianoRollEvent| {
                    if let ely_nsh_shadcn::PianoRollEvent::Move(p, s, to_p, to_s) = e {
                        said.update(|w| *w += &format!("move {p} {s} {to_p} {to_s};"))
                    }
                }),
        )
}

#[test]
fn keys_erase_and_draw_at_the_cursor() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.screen().matches("label:Note C4 at beat 1.1").unwrap());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:remove 60 0") && app.shows("TAP GRID"), "{:?}", app.screen().texts());
    app.press_key("right").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:add 60 1"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    piano_roll().label("roll").notes(vec![60, 0, 1])
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Bare>();
}

#[component]
fn Hostile() -> impl IntoElement {
    piano_roll().label("roll").labels(vec!["{note} {beat}".into()]).notes(vec![u32::MAX, 0, 1, 0, 15, 16, 90, 3, 2, 61, 15, 9])
}

#[test]
fn notes_off_the_grid_are_left_out_and_long_ones_end_with_the_bar() {
    let (app, _) = start::<Hostile>();
    let nodes = app.screen().layout_nodes();
    let shown = |label: &str| app.screen().id(label).ok().and_then(|id| nodes.iter().find(|n| n.id == id)).map(|n| n.bounds);
    let note = shown("label:C#4 4.4").expect("the note on the grid shows");
    assert!(note.size.width.0 <= 390.0 / 16.0, "{note:?}");
    assert!(shown("label:C-1 4.4").is_none() && shown("label:F#6 1.4").is_none());
}

#[component]
fn Narrow() -> impl IntoElement {
    view().w(px(280.0)).child(piano_roll().label("roll").labels(vec!["{note} {beat}".into(), "Snap 1/16".into()]))
}

#[test]
fn the_snap_legend_stays_clear_of_the_beats() {
    let (app, _) = start::<Narrow>();
    let nodes = app.screen().layout_nodes();
    let line = |words: &str| nodes.iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text == words)).unwrap().bounds;
    let (beat, legend) = (line("4"), line("Snap 1/16"));
    assert!(beat.origin.x + px(16.0) <= legend.origin.x || legend.origin.y + legend.size.height <= beat.origin.y, "beat {beat:?} under legend {legend:?}");
}

#[test]
fn shift_and_an_arrow_move_the_note_under_the_cursor() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    for key in ["tab", "shift+left", "shift+down", "shift+right", "shift+up", "left", "shift+up"] {
        app.press_key(key).unwrap();
    }
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:move 60 0 60 1;move 60 1 61 1;"), "a note stops at the edges and moves with the cursor: {:?}", app.screen().texts());
    assert!(app.screen().matches("label:Note C#4 at beat 1.2").unwrap());
}
