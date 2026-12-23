//! 0003 ToggleButton: a press reports the flipped state; screen readers hear it pressed; a short label still takes 44 pt touches.

use ely_nsh_shadcn::{IconGlyph, Size, ToggleButtonVariant, toggle_button};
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

#[component]
fn Outlined() -> impl IntoElement {
    let on = signal(false);
    view().items_start().child(toggle_button().label("arm").variant(ToggleButtonVariant::Outline).pressed(move || on.get()).on_change(move |v: &bool| on.set(*v)))
}

#[test]
fn turning_on_sets_the_label_heavier_at_the_same_width() {
    let (mut app, _) = start::<Outlined>();
    let label = |app: &nsh_testing::Headless| {
        let node = app.screen().layout_nodes().into_iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text == "arm")).unwrap();
        (node.bounds.size.width, node.text.unwrap().text.spans[0].style.font_weight)
    };
    let off = label(&app);
    app.press("arm").unwrap();
    assert!(app.settle(), "the app never settled");
    let on = label(&app);
    assert_eq!(off.0, on.0);
    assert!(off.1 < on.1, "{off:?} {on:?}");
}
