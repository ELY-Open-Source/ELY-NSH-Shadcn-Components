//! 0339 ChordPad: a pad strikes its chord; the strum key toggles.

use ely_nsh_shadcn::chord_pad;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            chord_pad()
                .label("chords")
                .chords(vec!["C".into(), "Dm".into()])
                .value("C")
                .labels(vec!["KEY {key}".into(), "STRUM".into()])
                .on_play(move |i: &u32| said.set(format!("play {i}")))
                .on_strum(move |on: &bool| said.set(format!("strum {on}"))),
        )
}

#[test]
fn pads_play_and_strum_toggles() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("KEY C"), "{:?}", app.screen().texts());
    app.press("label:Dm").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:play 1"), "{:?}", app.screen().texts());
    app.press("label:STRUM").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:strum true"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    ely_nsh_shadcn::chord_pad().label("chords").chords(vec!["C".into()])
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Bare>();
}

#[component]
fn Narrow() -> impl IntoElement {
    view().w(px(320.0)).child(ely_nsh_shadcn::chord_pad().label("chords").value("C").labels(vec!["Key {key}".into(), "Strum".into()]))
}

#[test]
fn the_key_is_never_cut() {
    let (app, _) = crate::start::<Narrow>();
    let nodes = app.screen().layout_nodes();
    let key = nodes.iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text == "Key C")).unwrap().bounds;
    // Half an em a letter, less than any face takes.
    let needs = ely_nsh_shadcn::tokens::text::LABEL.size * 2.5;
    assert!(key.size.width >= needs, "{key:?} is narrower than {needs:?}");
}
