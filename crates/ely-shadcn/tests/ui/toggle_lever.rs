//! 0311 ToggleLever: a press throws the lever to the next position.

use ely_nsh_shadcn::toggle_lever;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            toggle_lever()
                .labels(vec!["phantom".into(), "slope".into()])
                .positions(vec![vec!["on".into(), "off".into()], vec!["12".into(), "24".into(), "48".into()]])
                .values(vec![0, 2])
                .on_change(move |ely_nsh_shadcn::ToggleLeverEvent::Change(l, p): &ely_nsh_shadcn::ToggleLeverEvent| said.set(format!("change {l} {p}"))),
        )
}

#[test]
fn a_press_throws_the_lever() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.press("label:phantom: on").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 0 1"), "{:?}", app.screen().texts());
    app.press("label:slope: 48").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 1 0"), "{:?}", app.screen().texts());
}
