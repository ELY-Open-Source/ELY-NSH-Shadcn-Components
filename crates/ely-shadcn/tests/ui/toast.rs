//! 0082 Toast: it stands at the bottom of the screen, stacks with the others, waits while it is held, and reports its close once after the fade; a snackbar fits a phone.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::{ToastVariant, toast, tokens::{motion, size, space}};
use nsh_core::{platform::Os, prelude::*, time::Clock};
use nsh_testing::{DragOptions, Headless};

use crate::{SCREEN, start_on, touch_target};

/// Longer than a toast stays.
const LONG: Duration = Duration::from_secs(8);

#[component]
fn Probe() -> impl IntoElement {
    let (open, closed) = (signal(false), signal(0));
    view()
        .child(toast().open(open).title("stored").body("slot 04").dismiss("dismiss").on_close(move || {
            open.set(false);
            closed.update(|n| *n += 1);
        }))
        .child(ely_nsh_shadcn::button().label("raise").on_press(move || open.set(true)))
        .child(ely_nsh_shadcn::button().label("lower").on_press(move || open.set(false)))
        .child(text(move || format!("closed:{}", closed.get())))
}

/// `C` on a clock the test moves.
fn paused<C: nsh_core::element::Component>() -> (Headless, crate::Seen)
where
    C::Props: Default,
{
    let (mut app, seen) = start_on::<C>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    (app, seen)
}

/// Lets `ms` milliseconds pass.
fn pass(app: &mut Headless, ms: f32) {
    app.run_for(Duration::from_millis(ms as u64 + 20)).unwrap();
}

#[test]
fn dismiss_closes_after_the_fade() {
    let (mut app, _) = paused::<Probe>();
    app.press("raise").unwrap();
    pass(&mut app, motion::FAST);
    assert!(app.shows("stored"), "{:?}", app.screen().texts());
    app.press("label:dismiss").unwrap();
    pass(&mut app, motion::BASE);
    assert!(app.shows("closed:1"), "{:?}", app.screen().texts());
    assert!(!app.shows("stored"), "{:?}", app.screen().texts());
}

#[test]
fn it_goes_by_itself_and_can_be_raised_again() {
    let (mut app, _) = paused::<Probe>();
    for round in 1..=2 {
        app.press("raise").unwrap();
        pass(&mut app, motion::BASE);
        assert!(app.shows("stored"), "round {round}: {:?}", app.screen().texts());
        app.run_for(LONG).unwrap();
        assert!(!app.shows("stored") && app.shows(&format!("closed:{round}")), "round {round}: {:?}", app.screen().texts());
    }
}

#[test]
fn it_stands_at_the_bottom_of_the_screen() {
    let (mut app, seen) = paused::<Probe>();
    app.press("raise").unwrap();
    pass(&mut app, motion::BASE);
    let bounds = app.screen().layout("label:stored slot 04").unwrap().unwrap().bounds;
    assert_eq!(bounds.origin.y + bounds.size.height, SCREEN.height - space::S4);
    let target = touch_target(&app, &seen, "label:dismiss");
    assert!(target.width >= size::TOUCH_MIN && target.height >= size::TOUCH_MIN, "{target:?}");
}

#[test]
fn a_finger_on_it_stops_its_clock() {
    let (mut app, _) = paused::<Probe>();
    app.press("raise").unwrap();
    pass(&mut app, motion::BASE);
    app.drag_and_hold("label:stored slot 04", point(px(0.0), px(0.0)), DragOptions::default()).unwrap();
    app.run_for(LONG).unwrap();
    assert!(app.shows("stored"), "it went under the finger: {:?}", app.screen().texts());
    app.drop_held().unwrap();
    app.run_for(LONG).unwrap();
    assert!(app.shows("closed:1"), "{:?}", app.screen().texts());
}

#[test]
fn a_swipe_sends_it_away() {
    let (mut app, _) = paused::<Probe>();
    app.press("raise").unwrap();
    pass(&mut app, motion::BASE);
    app.drag("label:stored slot 04", point(px(160.0), px(0.0)), DragOptions::default()).unwrap();
    pass(&mut app, motion::BASE);
    assert!(app.shows("closed:1") && !app.shows("stored"), "{:?}", app.screen().texts());
}

#[test]
fn an_app_that_lowers_it_hears_nothing() {
    let (mut app, _) = paused::<Probe>();
    app.press("raise").unwrap();
    pass(&mut app, motion::BASE);
    app.press("lower").unwrap();
    pass(&mut app, motion::BASE);
    assert!(app.shows("closed:0") && !app.shows("stored"), "{:?}", app.screen().texts());
}

#[test]
fn raised_again_while_it_goes_it_comes_back() {
    let (mut app, _) = paused::<Probe>();
    app.press("raise").unwrap();
    pass(&mut app, motion::BASE);
    app.press("lower").unwrap();
    pass(&mut app, motion::BASE / 4.0);
    app.press("raise").unwrap();
    pass(&mut app, motion::BASE);
    assert!(app.shows("stored") && app.shows("closed:0"), "{:?}", app.screen().texts());
}

#[component]
fn Stack() -> impl IntoElement {
    let raised = signal(Vec::<u32>::new());
    let acted = signal(0);
    view()
        .child(ely_nsh_shadcn::button().label("raise").on_press(move || raised.update(|r| {
            let next = r.last().map_or(1, |n| n + 1);
            r.push(next);
        })))
        .child(text(move || format!("left:{:?} acted:{}", raised.get(), acted.get())))
        .child(each(raised, |n: &u32| *n, move |n, _| {
            let n = n.get_untracked();
            toast().open(true).title(format!("toast {n}")).action(format!("act {n}")).on_action(move || acted.set(n)).on_close(move || raised.update(|r| r.retain(|m| *m != n)))
        }))
}

#[test]
fn escape_and_an_action_close_the_newest_of_a_stack() {
    let (mut app, _) = paused::<Stack>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    for _ in 0..3 {
        app.press("raise").unwrap();
        pass(&mut app, motion::BASE);
    }
    assert!(app.shows("left:[1, 2, 3] acted:0"), "{:?}", app.screen().texts());
    app.press_key("escape").unwrap();
    pass(&mut app, motion::BASE);
    assert!(app.shows("left:[1, 2] acted:0"), "{:?}", app.screen().texts());
    app.press("act 2").unwrap();
    pass(&mut app, motion::BASE);
    assert!(app.shows("left:[1] acted:2"), "{:?}", app.screen().texts());
}

#[test]
fn a_pointer_on_a_stack_stops_the_clocks_of_all() {
    let (mut app, _) = paused::<Stack>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    for _ in 0..2 {
        app.press("raise").unwrap();
        pass(&mut app, motion::BASE);
    }
    app.hover("label:toast 2").unwrap();
    app.run_for(LONG).unwrap();
    assert!(app.shows("left:[1, 2] acted:0"), "{:?}", app.screen().texts());
    app.hover("label:raise").unwrap();
    app.run_for(LONG).unwrap();
    assert!(app.shows("left:[] acted:0"), "{:?}", app.screen().texts());
}

#[component]
fn Both() -> impl IntoElement {
    let open = signal(false);
    view()
        .child(ely_nsh_shadcn::button().label("raise").on_press(move || open.set(true)))
        .child(toast().open(open).title("notice"))
        .child(toast().open(open).title("message").variant(ToastVariant::Snack))
}

#[test]
fn on_a_wide_screen_a_toast_stands_right_and_a_snackbar_in_the_middle() {
    let (mut app, _) = paused::<Both>();
    app.set_viewport(nsh_core::Size::new(px(1000.0), px(700.0))).unwrap();
    app.press("raise").unwrap();
    pass(&mut app, motion::BASE);
    let bounds = |label: &str| app.screen().layout(&format!("label:{label}")).unwrap().unwrap().bounds;
    let (notice, message) = (bounds("notice"), bounds("message"));
    assert_eq!(notice.origin.x + notice.size.width, px(1000.0) - space::S4);
    assert!((message.origin.x.0 + message.size.width.0 / 2.0 - 500.0).abs() < 1.0, "{message:?}");
    assert_eq!(notice.origin.y + notice.size.height, message.origin.y + message.size.height);
}

#[component]
fn Snack() -> impl IntoElement {
    let open = signal(false);
    view()
        .child(toast().open(open).variant(ToastVariant::Snack).title("stored in slot 04").action("undo").dismiss("dismiss"))
        .child(ely_nsh_shadcn::button().label("raise").on_press(move || open.set(true)))
}

#[test]
fn a_snack_bar_fits_a_phone() {
    let (mut app, _) = paused::<Snack>();
    app.press("raise").unwrap();
    pass(&mut app, motion::FAST);
    assert!(app.shows("stored in slot 04"), "{:?}", app.screen().texts());
    assert!(!app.screen().matches("label:dismiss").unwrap(), "a snackbar has no dismiss button");
    let reach = app.screen().layout_nodes().into_iter().map(|n| n.bounds.origin.x.0 + n.bounds.size.width.0).fold(0.0, f32::max);
    assert!(reach <= SCREEN.width.0, "the snack bar reaches {reach} on a {} phone", SCREEN.width.0);
}
