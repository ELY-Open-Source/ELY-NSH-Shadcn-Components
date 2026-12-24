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

#[component]
fn Leaving() -> impl IntoElement {
    let names = signal(["ada", "bo", "cy"].map(SharedString::from).to_vec());
    view()
        .child(video_grid().label("call").names(names).speaker(0u32).labels(vec!["".into(), "".into(), "pin".into(), "unpin".into()]).variant(ely_nsh_shadcn::VideoGridVariant::Spotlight))
        .child(ely_nsh_shadcn::button().label("cy leaves").on_press(move || names.set(["ada", "bo"].map(SharedString::from).to_vec())))
}

#[test]
fn once_the_pinned_one_leaves_the_speaker_is_large_again() {
    let (mut app, _) = start::<Leaving>();
    app.press("label:pin cy").unwrap();
    assert!(app.settle());
    app.press("label:cy leaves").unwrap();
    assert!(app.settle());
    let top = |name: &str| app.screen().layout(&format!("label:pin {name}")).unwrap().unwrap().bounds.origin.y;
    assert!(top("ada") < top("bo"), "{:?} {:?}", top("ada"), top("bo"));
}
