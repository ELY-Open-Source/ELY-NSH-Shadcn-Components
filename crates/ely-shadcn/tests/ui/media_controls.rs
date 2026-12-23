//! 0243 MediaControls: the play key, the skip keys and settings report.

use ely_nsh_shadcn::{MediaControlsVariant, media_controls};
use nsh_core::{Size, prelude::*};

use crate::{start, start_desktop};

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(media_controls().label("transport").at(30.0).duration(120.0).labels(names("play pause back fwd set rail")).on_play(move |p: &bool| said.set(format!("play {p}"))).on_seek(move |t: &f64| said.set(format!("seek {t}"))).on_settings(move || said.set("settings".into())))
        .child(media_controls().label("float").variant(MediaControlsVariant::Float))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn keys_report() {
    let (mut app, _) = start::<Probe>();
    app.press("label:play").unwrap();
    assert!(app.shows("said:play true"));
    app.press("label:fwd").unwrap();
    assert!(app.shows("said:seek 40") && app.shows("00:40"), "{:?}", app.screen().texts());
    app.press("label:back").unwrap();
    assert!(app.shows("said:seek 30"));
    app.press("label:set").unwrap();
    assert!(app.shows("said:settings"));
}

/// In parents as wide as the screen and as wide as their content.
#[component]
fn Widths() -> impl IntoElement {
    let one = |label: &'static str| media_controls().label(label).at(30.0).duration(120.0).labels(names("play pause back fwd set rail"));
    view().child(view().w_full().child(one("full"))).child(view().flex_row().child(view().child(one("hugged"))))
}

fn sweep(mut app: nsh_testing::Headless) {
    for wide in (200..=1400).step_by(8).chain((200..1400).rev().step_by(40)) {
        app.set_viewport(Size::new(px(wide as f32), px(2000.0))).unwrap();
        assert!(app.settle(), "the app never settled at {wide} pt");
        for name in ["full", "hugged"] {
            let found = app.screen().layout(&format!("label:{name}")).unwrap().unwrap().bounds.size.width;
            assert!(found > px(0.0) && found.0 <= wide as f32 + 0.5, "{name} is {found:?} at {wide} pt");
        }
    }
}

#[test]
fn every_width_settles_on_a_phone() {
    sweep(start::<Widths>().0);
}

#[test]
fn every_width_settles_on_a_desktop() {
    sweep(start_desktop::<Widths>());
}
