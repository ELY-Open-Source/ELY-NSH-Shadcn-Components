//! 0082 Toast: it stands at the bottom of the screen, stacks with the others, out of reach while it is folded, waits while it is held, and reports its close once after the fade; a snackbar fits a phone and shares the stack of the toasts where there is no room beside them.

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
    app.set_viewport(WIDE).unwrap();
    app.press("raise").unwrap();
    pass(&mut app, motion::BASE);
    let (notice, message) = (place(&app, "notice"), place(&app, "message"));
    assert_eq!(notice.origin.x + notice.size.width, WIDE.width - space::S4);
    assert!((message.center().x - WIDE.width / 2.0).0.abs() < 1.0, "{message:?}");
    assert_eq!(notice.origin.y + notice.size.height, message.origin.y + message.size.height);
}

/// A window with room for a snackbar beside a toast.
const WIDE: nsh_core::Size<Points> = nsh_core::Size { width: Points(1280.0), height: Points(700.0) };

/// A tablet, without that room.
const TABLET: nsh_core::Size<Points> = nsh_core::Size { width: Points(768.0), height: Points(1024.0) };

/// Where the toast named `label` stands.
fn place(app: &Headless, label: &str) -> Bounds<Points> {
    app.screen().layout(&format!("label:{label}")).unwrap().unwrap().bounds
}

/// Two toasts raised apart; the second turns from a toast into a snackbar and back.
#[component]
fn Pair() -> impl IntoElement {
    let (first, second, snack) = (signal(false), signal(false), signal(false));
    let look = Prop::bind(move || if snack.get() { ToastVariant::Snack } else { ToastVariant::Default });
    view()
        .child(ely_nsh_shadcn::button().label("raise first").on_press(move || first.set(true)))
        .child(ely_nsh_shadcn::button().label("raise second").on_press(move || second.set(true)))
        .child(ely_nsh_shadcn::button().label("turn").on_press(move || snack.update(|s| *s = !*s)))
        .child(toast().open(first).title("one").body("with a description").on_close(move || first.set(false)))
        .child(toast().open(second).title("two").variant(look).on_close(move || second.set(false)))
}

/// [`Pair`] in a window of `size`, each of `steps` pressed and given a second.
fn after(size: nsh_core::Size<Points>, steps: &[&str]) -> Headless {
    let (mut app, _) = paused::<Pair>();
    app.set_viewport(size).unwrap();
    for step in steps {
        app.press(step).unwrap();
        pass(&mut app, motion::TICK);
    }
    app
}

#[test]
fn a_toast_and_a_snackbar_share_the_first_ones_stack_until_both_fit_side_by_side() {
    let mut app = after(TABLET, &["turn", "raise first", "raise second"]);
    let (one, two) = (place(&app, "one with a description"), place(&app, "two"));
    assert_eq!(two.origin.x + two.size.width, TABLET.width - space::S4);
    assert_eq!((one.origin.x, one.size), (two.origin.x, two.size), "the toast is not folded behind the snackbar");
    app.set_viewport(WIDE).unwrap();
    pass(&mut app, motion::BASE);
    let (one, two) = (place(&app, "one with a description"), place(&app, "two"));
    assert_eq!(one.origin.x + one.size.width, WIDE.width - space::S4);
    assert!((two.center().x - WIDE.width / 2.0).0.abs() < 1.0 && one.size.height > two.size.height, "{one:?} {two:?}");

    let app = after(TABLET, &["turn", "raise second", "raise first"]);
    let (one, two) = (place(&app, "one with a description"), place(&app, "two"));
    assert!((one.center().x - TABLET.width / 2.0).0.abs() < 1.0, "{one:?}");
    assert_eq!((one.origin.x, one.size), (two.origin.x, two.size), "the snackbar is not folded behind the toast");
}

#[test]
fn a_shared_stack_stays_where_it_is_when_its_first_toast_goes() {
    let mut app = after(TABLET, &["turn", "raise first", "raise second"]);
    pass(&mut app, motion::HOLD * 4.0 - motion::TICK * 2.0 + motion::BASE);
    assert!(!app.shows("one") && app.shows("two"), "{:?}", app.screen().texts());
    let two = place(&app, "two");
    assert_eq!(two.origin.x + two.size.width, TABLET.width - space::S4);
}

#[test]
fn a_look_that_changes_takes_the_toast_to_its_other_stack() {
    let mut app = after(WIDE, &["raise first", "raise second"]);
    let alone = |app: &Headless| place(app, "one with a description").size.height > place(app, "two").size.height;
    assert!(!alone(&app), "the first toast is not folded behind the second");
    for unfolded in [true, false] {
        app.press("turn").unwrap();
        pass(&mut app, motion::BASE);
        assert_eq!(alone(&app), unfolded);
    }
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

#[test]
fn a_folded_toast_has_nothing_to_press_or_read_until_the_stack_fans_out() {
    let (mut app, _) = paused::<Stack>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    for _ in 0..2 {
        app.press("raise").unwrap();
        pass(&mut app, motion::BASE);
    }
    let said = |app: &Headless| format!("{:?}", app.screen().accessibility(None)).contains("\"act 1\"");
    let pressed = |app: &Headless| app.screen().press_target("act 1").unwrap().is_some();
    assert_eq!((said(&app), pressed(&app)), (false, false));
    app.hover("label:toast 2").unwrap();
    pass(&mut app, motion::BASE);
    assert_eq!((said(&app), pressed(&app)), (true, true));
    app.press("act 1").unwrap();
    pass(&mut app, motion::BASE);
    assert!(app.shows("left:[2] acted:1"), "{:?}", app.screen().texts());
}

#[test]
fn the_keyboard_comes_to_the_newest_toast_and_fans_out_the_others() {
    let (mut app, _) = paused::<Stack>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    for _ in 0..2 {
        app.press("raise").unwrap();
        pass(&mut app, motion::BASE);
    }
    // The button that raises them, then the newest.
    for _ in 0..2 {
        app.press_key("tab").unwrap();
    }
    app.run_for(LONG).unwrap();
    assert!(app.shows("left:[1, 2] acted:0"), "a toast went from under the keyboard: {:?}", app.screen().texts());
    app.press_key("shift+tab").unwrap();
    app.press_key("enter").unwrap();
    pass(&mut app, motion::BASE);
    assert!(app.shows("left:[2] acted:1"), "{:?}", app.screen().texts());
}
