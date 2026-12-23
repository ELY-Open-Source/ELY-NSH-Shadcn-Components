//! 0242 Scrubber: the times frame the rail, the keys seek a second, the chapter under the playhead is named.

use ely_nsh_shadcn::{ScrubberVariant, scrubber};
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .p(px(40.0))
        .child(scrubber().label("seek").value(30.0).duration(120.0).buffered(60.0).buffer_label("loaded").on_seek(move |t: &f64| said.set(format!("seek {t}"))))
        .child(scrubber().label("chapters").value(50.0).duration(100.0).marks(vec![0.0, 40.0]).chapters(vec!["boot".into(), "lock".into()]).variant(ScrubberVariant::Chapters))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn keys_seek_and_chapters_are_named() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("00:30") && app.shows("-01:30") && app.shows("lock"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:seek 31") && app.shows("00:31"), "{:?}", app.screen().texts());
}
