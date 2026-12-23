//! 0003 ToggleButton: a press reports the flipped state; screen readers hear it pressed; a short label still takes 44 pt touches.

use ely_nsh_shadcn::{IconGlyph, Size, toggle_button};
use nsh_core::prelude::*;

use crate::{start, touch_target};

#[component]
fn Probe() -> impl IntoElement {
    let on = signal(false);
    view()
        .child(toggle_button().label("arm").pressed(move || on.get()).on_change(move |v: &bool| on.set(*v)))
        .child(view().flex_row().child(toggle_button().label("B").icon(Some(IconGlyph::Pin)).size(Size::Small)))
        .child(text(move || format!("on:{}", on.get())))
}

#[test]
fn presses_flip_it_and_screen_readers_hear_the_state() {
    let (mut app, _) = start::<Probe>();
    app.press("arm").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("on:true"));
    assert_eq!(app.screen().accessibility_state("role:button[arm]").unwrap().pressed, Some(nsh_core::Checked::True));
    app.press("arm").unwrap();
    assert!(app.settle());
    assert!(app.shows("on:false"));
}

#[test]
fn touch_idiom_grows_a_small_toggle_to_44pt() {
    let (app, seen) = start::<Probe>();
    let target = touch_target(&app, &seen, "B");
    assert!(target.width.0 >= 44.0 && target.height.0 >= 44.0, "{target:?}");
}
