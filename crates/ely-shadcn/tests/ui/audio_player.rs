//! 0231 AudioPlayer: the deck shows its title and times, the play key reports and flips, the transport keys report.

use ely_nsh_shadcn::{AudioPlayerVariant, audio_player};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let labels = names("play pause prev next wave in left loopoff loopon");
    view()
        .child(audio_player().src("take.wav").title("take 04").source("ely-01").peaks(vec![0.2, 0.8, 0.5, 1.0]).labels(labels.clone()).on_play(move |p: &bool| said.set(format!("play {p}"))).on_next(move || said.set("next".into())))
        .child(audio_player().src("strip.wav").title("strip").labels(labels).variant(AudioPlayerVariant::Strip))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn keys_report_and_the_play_key_flips() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("take 04") && app.shows("00:00") && app.shows("-00:00"), "{:?}", app.screen().texts());
    app.press("label:play >> nth=0").unwrap();
    assert!(app.shows("said:play true"), "{:?}", app.screen().texts());
    app.press("label:next").unwrap();
    assert!(app.shows("said:next"));
}
