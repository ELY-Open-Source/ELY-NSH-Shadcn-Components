//! 0237 ImageCropper: the arrow keys move the frame; the rotate key turns a quarter and the reset key brings it back.

use ely_nsh_shadcn::image_cropper;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .w(px(360.0))
        .child(
            image_cropper()
                .src("a.png")
                .label("aspect")
                .aspects(names("free 1:1"))
                .labels(names("frame tl tr bl br turn reset"))
                .on_change(move |r: &Vec<f64>| said.set(format!("rect {:.2} {:.2}", r[0], r[1])))
                .on_rotate(move |t: &u32| said.set(format!("turn {t}"))),
        )
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn keys_move_the_frame_and_keys_turn_it() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:rect 0.11 0.10"), "{:?}", app.screen().texts());
    app.press("text:TURN").unwrap();
    assert!(app.shows("said:turn 1"));
    app.press("text:RESET").unwrap();
    assert!(app.shows("said:rect 0.10 0.10"), "{:?}", app.screen().texts());
}
