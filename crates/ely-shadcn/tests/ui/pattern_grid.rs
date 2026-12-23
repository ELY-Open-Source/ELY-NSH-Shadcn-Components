//! 0334 PatternGrid: a press queues a slot for the next bar.

use ely_nsh_shadcn::pattern_grid;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            pattern_grid()
                .label("bank")
                .patterns(vec!["A01".into(), "A02".into()])
                .labels(vec!["QUEUED".into(), "PLAYING".into()])
                .on_queue(move |i: &u32| said.set(format!("queue {i}"))),
        )
}

#[test]
fn press_queues_a_slot() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.screen().matches("label:A01 PLAYING").unwrap());
    app.press("label:A02").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:queue 1"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:A02 QUEUED").unwrap());
}

#[component]
fn Bare() -> impl IntoElement {
    pattern_grid().label("bank").patterns(vec!["A01".into()])
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Bare>();
}

#[component]
fn Shrinking() -> impl IntoElement {
    let (said, few) = (signal(String::new()), signal(false));
    set_timeout(std::time::Duration::from_millis(500), move || few.set(true));
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(pattern_grid().label("bank").patterns(move || if few.get() { vec!["A01".into()] } else { vec!["A01".into(), "A02".into()] }).on_change(move |i: &u32| said.set(format!("change {i}"))))
}

#[test]
fn a_pattern_gone_before_its_bar_never_starts() {
    let (mut app, _) = crate::start_on::<Shrinking>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    app.press("label:A02").unwrap();
    app.run_for(std::time::Duration::from_millis(2500)).unwrap();
    assert!(app.shows("said:"), "{:?}", app.screen().texts());
}
