//! 0001 Button: presses, and touch targets grown to 44 pt on touch idioms.

use ely_nsh_shadcn::{IconGlyph, Size, StackVariant, button, stack};
use nsh_core::prelude::*;

use crate::{frame, frame_of, inside, slop, start};

const NARROW: f32 = 200.0;
const LONG: &str = "Invite everyone in the organization";

#[component]
fn Probe() -> impl IntoElement {
    let pressed = signal(0);
    view()
        .child(button().label("tall").on_press(move || pressed.update(|n| *n += 1)))
        .child(stack().variant(StackVariant::Row).child(button().label("i").size(Size::Small)))
        .child(button().label("off").disabled(true).on_press(move || pressed.update(|n| *n += 1)))
        .child(view().w(px(NARROW)).child(button().label(LONG).icon(Some(IconGlyph::Plus))))
        .child(text(move || format!("pressed:{}", pressed.get())))
}

#[test]
fn presses_report_unless_disabled() {
    let (mut app, _) = start::<Probe>();
    app.press("tall").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("pressed:1"));
    assert!(!app.screen().enabled("off").unwrap());
}

#[test]
fn a_long_label_stays_inside() {
    let (app, seen) = start::<Probe>();
    let target = app.screen().press_target(LONG).unwrap().unwrap();
    let button = frame(&seen, target);
    let items = seen.lock().unwrap();
    let label = inside(&items, target).into_iter().filter_map(|id| frame_of(&items, id)).map(|bounds| bounds.origin.x + bounds.size.width).fold(px(0.0), Points::max);
    assert!(button.size.width <= px(NARROW), "{button:?}");
    assert!(label <= button.size.width, "{label:?} in {button:?}");
}

#[test]
fn touch_idiom_widens_a_36pt_button_to_44pt() {
    let (app, seen) = start::<Probe>();
    let tall = slop(&app, &seen, "tall");
    assert_eq!((tall.top, tall.bottom), (px(4.0), px(4.0)));
}

#[test]
fn touch_idiom_widens_a_narrow_button_to_44pt_both_ways() {
    let (app, seen) = start::<Probe>();
    let size = frame(&seen, app.screen().press_target("i").unwrap().unwrap()).size;
    let slop = slop(&app, &seen, "i");
    assert_eq!((size.width, slop.left, slop.right), (px(44.0), px(0.0), px(0.0)));
    assert_eq!(size.height + slop.top + slop.bottom, px(44.0));
}
