//! 0239 VolumeControl: the key mutes and restores the level, the readout following.

use ely_nsh_shadcn::{VolumeControlVariant, volume_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(volume_control().label("level").value(0.5).mute("mute").unmute("unmute").on_mute(move |m: &bool| said.set(format!("mute {m}"))))
        .child(volume_control().label("meter").value(0.9).variant(VolumeControlVariant::Meter))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn the_key_mutes_and_restores() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("50%") && app.shows("90%"), "{:?}", app.screen().texts());
    app.press("label:mute").unwrap();
    assert!(app.shows("said:mute true") && app.shows("0%"), "{:?}", app.screen().texts());
    app.press("label:unmute").unwrap();
    assert!(app.shows("said:mute false") && app.shows("50%"));
}
