//! 0281 VideoGrid: the speaker and the muted are heard; pinning reports; the rest fold into a count tile.

use ely_nsh_shadcn::video_grid;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            video_grid()
                .label("call")
                .names(vec!["ada".into(), "bo".into(), "cy".into(), "di".into()])
                .muted(vec![1])
                .speaker(0u32)
                .labels(vec!["{name} muted".into(), "{name} speaking".into(), "pin".into(), "unpin".into(), "+{n}".into()])
                .max(3u32)
                .on_pin(move |e: &ely_nsh_shadcn::VideoGridEvent| said.set(format!("{e:?}"))),
        )
}

#[test]
fn tiles_say_who_speaks_and_pins_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.screen().matches("label:ada, ada speaking").unwrap());
    assert!(app.screen().matches("label:bo, bo muted").unwrap());
    assert!(app.shows("+1"), "{:?}", app.screen().texts());
    app.press("label:pin cy").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:Pin(2, true)"), "{:?}", app.screen().texts());
    app.press("label:unpin cy").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:Pin(2, false)"), "{:?}", app.screen().texts());
}
