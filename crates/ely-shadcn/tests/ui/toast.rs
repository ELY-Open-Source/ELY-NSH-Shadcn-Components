//! 0082 Toast: it shows when opened and reports its close after the fade when dismissed; a snack bar fits a phone.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::{ToastVariant, toast, tokens::motion};
use nsh_core::{prelude::*, time::Clock};

use crate::{SCREEN, start_on};

#[component]
fn Probe() -> impl IntoElement {
    let (open, closed) = (signal(false), signal(0));
    view()
        .child(toast().open(open).title("stored").body("slot 04").dismiss("dismiss").on_close(move || {
            open.set(false);
            closed.update(|n| *n += 1);
        }))
        .child(ely_nsh_shadcn::button().label("raise").on_press(move || open.set(true)))
        .child(text(move || format!("closed:{}", closed.get())))
}

#[test]
fn dismiss_closes_after_the_fade() {
    let (mut app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    app.press("RAISE").unwrap();
    app.run_for(Duration::from_millis(motion::FAST as u64 + 20)).unwrap();
    assert!(app.shows("STORED"), "{:?}", app.screen().texts());
    app.press("label:dismiss").unwrap();
    app.run_for(Duration::from_millis(motion::BASE as u64 + 20)).unwrap();
    assert!(app.shows("closed:1"), "{:?}", app.screen().texts());
    assert!(!app.shows("STORED"), "{:?}", app.screen().texts());
}

#[component]
fn Snack() -> impl IntoElement {
    let open = signal(false);
    view()
        .child(toast().open(open).variant(ToastVariant::Snack).title("stored in slot 04").action("undo"))
        .child(ely_nsh_shadcn::button().label("raise").on_press(move || open.set(true)))
}

#[test]
fn a_snack_bar_fits_a_phone() {
    let (mut app, _) = start_on::<Snack>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    app.press("RAISE").unwrap();
    app.run_for(Duration::from_millis(motion::FAST as u64 + 20)).unwrap();
    assert!(app.shows("STORED IN SLOT 04"), "{:?}", app.screen().texts());
    let reach = app.screen().layout_nodes().into_iter().map(|n| n.bounds.origin.x.0 + n.bounds.size.width.0).fold(0.0, f32::max);
    assert!(reach <= SCREEN.width.0, "the snack bar reaches {reach} on a {} phone", SCREEN.width.0);
}
