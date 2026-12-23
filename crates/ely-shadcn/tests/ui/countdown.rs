//! 0210 Countdown: the time left splits into days, hours, minutes and seconds and follows the clock; at the moment, and after it, the closing words show; numbers too large for the width step down.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::{CountdownVariant, Size, countdown, tokens::text::{DISPLAY, STAT}};
use nsh_core::{prelude::*, time::Clock};
use nsh_testing::Headless;

use crate::{start, start_on};

fn units() -> Vec<SharedString> {
    ["days", "hrs", "min", "sec"].map(SharedString::from).to_vec()
}

#[component]
fn Probe() -> impl IntoElement {
    let now = nsh_core::time::unix_ms();
    view()
        .child(countdown().label("window").target(now + 90_061_000.0).units(units()).done("over"))
        .child(countdown().label("soon").target(now + 2000.0).units(units()).done("begun").variant(CountdownVariant::Inline))
        .child(countdown().label("closed").target(now - 1000.0).done("ended").variant(CountdownVariant::Inline))
}

/// What screen readers hear of the countdown called `label`.
fn heard(app: &Headless, label: &str) -> String {
    app.screen().accessibility(Some(&format!("label:{label}"))).unwrap().and_then(|node| node.value).map(|text| text.to_string()).unwrap_or_default()
}

#[test]
fn the_units_split_and_a_past_moment_is_over() {
    let (app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(1_798_000_000)));
    let texts = app.screen().texts().join("|");
    assert!(texts.contains("days") && texts.contains("sec") && app.shows("ended"), "{texts}");
    assert_eq!(heard(&app, "window"), "1 days 1 hrs 1 min 1 sec");
    assert_eq!(heard(&app, "closed"), "ended");
}

#[test]
fn it_follows_the_clock_down_to_the_moment() {
    let (mut app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(1_798_000_000)));
    app.run_for(Duration::from_secs(1)).unwrap();
    assert!(app.settle());
    assert_eq!(heard(&app, "window"), "1 days 1 hrs 1 min 0 sec");
    app.run_for(Duration::from_secs(4)).unwrap();
    assert!(app.settle());
    assert!(heard(&app, "window").starts_with("1 days 1 hrs 0 min 5"), "{}", heard(&app, "window"));
    assert_eq!(heard(&app, "soon"), "begun");
    assert!(app.shows("begun"), "{:?}", app.screen().texts());
}

#[component]
fn Unset() -> impl IntoElement {
    view().child(countdown().label("window").units(units()).done("over"))
}

#[test]
fn without_a_moment_it_stands_at_zero() {
    let (app, _) = start::<Unset>();
    assert!(!app.shows("over"), "{:?}", app.screen().texts());
    assert_eq!(heard(&app, "window"), "0 days 0 hrs 0 min 0 sec");
}

#[component]
fn Hugged() -> impl IntoElement {
    view().flex_row().child(countdown().label("window").units(units()).size(Size::Large))
}

#[component]
fn Narrow() -> impl IntoElement {
    view().w(px(200.0)).flex_row().child(countdown().label("window").units(units()).size(Size::Large))
}

/// The height of a digit on the screen.
fn digit(app: &Headless) -> Points {
    let nodes = app.screen().layout_nodes();
    nodes.iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text == "0")).unwrap().bounds.size.height
}

#[test]
fn numbers_too_large_for_the_width_step_down() {
    assert_eq!(digit(&start::<Hugged>().0), DISPLAY.line_height, "a parent as wide as the numbers shrinks them");
    assert_eq!(digit(&start::<Narrow>().0), STAT.line_height);
}

#[component]
fn Odd() -> impl IntoElement {
    let odd = |label: &'static str, target: f64| countdown().label(label).target(target).units(units()).done("over");
    view().child(odd("nan", f64::NAN)).child(odd("endless", f64::INFINITY)).child(odd("huge", 1e300)).child(odd("ancient", -1000.0)).child(odd("far", 8.64e15))
}

#[test]
fn a_moment_no_date_holds_is_none_and_one_before_1970_is_over() {
    let (app, _) = start::<Odd>();
    for label in ["nan", "endless", "huge"] {
        assert_eq!(heard(&app, label), "0 days 0 hrs 0 min 0 sec", "{label}");
    }
    assert_eq!(heard(&app, "ancient"), "over");
}

#[component]
fn Widened() -> impl IntoElement {
    let wide = signal(false);
    view()
        .child(text("widen").h(px(44.0)).on_press(move |_: &PressEvent| wide.set(true)).focusable(false))
        .child(view().w(move || if wide.get() { px(380.0) } else { px(200.0) }).flex_row().child(countdown().label("window").units(units()).size(Size::Large)))
}

#[test]
fn numbers_stepped_down_grow_again_with_the_room() {
    let (mut app, _) = start::<Widened>();
    assert_eq!(digit(&app), STAT.line_height);
    app.press("text:widen").unwrap();
    assert!(app.settle());
    assert_eq!(digit(&app), DISPLAY.line_height);
}
