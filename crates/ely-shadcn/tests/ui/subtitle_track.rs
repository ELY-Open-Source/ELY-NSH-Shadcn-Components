//! 0241 SubtitleTrack: the cue at the playhead shows until captions go off; a transcript cue seeks to its start.

use ely_nsh_shadcn::{SubtitleTrackVariant, subtitle_track};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(subtitle_track().label("captions").off("off").tracks(names("en de")).cues(names("alpha beta gamma")).times(vec![0.0, 4.0, 8.0]).at(5.0).value(1).on_select(move |i: &u32| said.set(format!("track {i}"))))
        .child(subtitle_track().label("transcript").off("none").cues(names("one two")).times(vec![0.0, 6.0]).at(1.0).variant(SubtitleTrackVariant::Transcript).on_seek(move |t: &f64| said.set(format!("seek {t}"))))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn the_cue_shows_until_captions_go_off() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("beta"), "{:?}", app.screen().texts());
    app.press("label:off").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:track 0") && !app.shows("beta"), "{:?}", app.screen().texts());
    app.press("label:two").unwrap();
    assert!(app.shows("said:seek 6"), "{:?}", app.screen().texts());
}
