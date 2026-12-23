//! 0310 XYPad: the arrow keys move the puck; the readout shows both axes.

use ely_nsh_shadcn::xy_pad;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            xy_pad()
                .label("matrix")
                .labels(vec!["cutoff".into(), "reso".into(), "x {x} // y {y}".into(), "hold".into()])
                .value(vec![0.5, 0.5])
                .on_change(move |ely_nsh_shadcn::XYPadEvent::Change(x, y): &ely_nsh_shadcn::XYPadEvent| said.set(format!("change {x:.2} {y:.2}"))),
        )
}

#[test]
fn keys_move_the_puck() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 0.55 0.50"), "{:?}", app.screen().texts());
    assert!(app.shows("x 0.55 // y 0.50"), "{:?}", app.screen().texts());
}
