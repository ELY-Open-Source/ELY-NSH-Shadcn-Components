//! 0352 TapeReel: the transport keys report; the counter shows the position.

use ely_nsh_shadcn::tape_reel;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            tape_reel()
                .label("deck")
                .value(65.0)
                .speeds(vec!["7.5 ips".into(), "15 ips".into()])
                .labels(vec!["Play tape".into(), "Stop tape".into(), "Rewind tape".into(), "Fast forward".into(), "Time {time}".into()])
                .on_transport(move |e: &ely_nsh_shadcn::TapeReelEvent| {
                    if let ely_nsh_shadcn::TapeReelEvent::Transport(m, _) = e {
                        said.set(format!("transport {m}"))
                    }
                })
                .on_speed(move |i: &u32| said.set(format!("speed {i}"))),
        )
}

#[test]
fn transport_and_speed() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("Time 01:05"), "{:?}", app.screen().texts());
    app.press("label:Play tape").unwrap();
    assert!(app.shows("said:transport 1"), "{:?}", app.screen().texts());
    app.press("label:Stop tape").unwrap();
    assert!(app.shows("said:transport 0"), "{:?}", app.screen().texts());
    app.press("text:15 ips").unwrap();
    assert!(app.shows("said:speed 1"), "{:?}", app.screen().texts());
}
