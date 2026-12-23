//! 0030 MultiSelect: rows toggle into chips while the list stays open; a chip's button takes it out, the clear button all; the keys do as much on the desktop.

use ely_nsh_shadcn::multi_select;
use ely_nsh_shadcn::SelectItem;
use nsh_core::prelude::*;

use crate::{start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(String::from("none"));
    view()
        .child(
            multi_select()
                .label("channels")
                .items(vec![SelectItem::new("a", "alpha"), SelectItem::new("b", "beta"), SelectItem::new("c", "gamma")])
                .placeholder("add some")
                .words(["remove {item}", "clear channels", "find", "no channel"].map(SharedString::from).to_vec())
                .on_change(move |v: &Vec<String>| value.set(v.join(","))),
        )
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn rows_toggle_chips_and_a_chip_button_removes() {
    let (mut app, _) = start::<Probe>();
    assert_eq!(app.screen().count("label:clear channels").unwrap(), 0, "an empty box has a clear button");
    app.press("label:channels").unwrap();
    assert!(app.settle(), "the app never settled");
    app.type_text("label:find", "a").unwrap();
    assert!(app.settle());
    app.press("label:beta").unwrap();
    assert!(app.settle());
    app.press("label:alpha").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:b,a"), "the values come in the order chosen: {:?}", app.screen().texts());
    app.press_key("escape").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().count("label:find").unwrap(), 0, "Escape leaves the list open");
    app.press("label:remove alpha").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:b"), "{:?}", app.screen().texts());
    app.press("label:clear channels").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:") && app.shows("add some"), "{:?}", app.screen().texts());
}

#[test]
fn a_row_pressed_again_is_taken_out() {
    let mut app = start_desktop::<Probe>();
    app.press("label:channels").unwrap();
    assert!(app.settle());
    app.press_key("down").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:b"), "{:?}", app.screen().texts());
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:"), "{:?}", app.screen().texts());
}

#[test]
fn the_keys_close_the_list_and_take_the_chips_out() {
    let mut app = start_desktop::<Probe>();
    app.press_key("tab").unwrap();
    app.press_key("down").unwrap();
    assert!(app.settle());
    app.press_keys(&["enter", "down", "enter", "down", "enter"]).unwrap();
    assert!(app.settle());
    assert!(app.shows("value:a,b,c"), "{:?}", app.screen().texts());
    app.press_key("mod+enter").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().count("label:find").unwrap(), 0, "the list stays open");
    app.press_key("backspace").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:a,b"), "Backspace leaves the last chip: {:?}", app.screen().texts());
    app.press_key("shift+tab").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:a"), "{:?}", app.screen().texts());
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:") && app.shows("add some"), "the chip beside the one taken out has no focus: {:?}", app.screen().texts());
}

#[component]
fn Nameless() -> impl IntoElement {
    view().child(multi_select().label("channels").items(vec![SelectItem::new("a", "alpha")]).value(vec!["a".into()]).words(vec![]))
}

#[test]
fn without_names_there_are_no_buttons() {
    let (app, _) = start::<Nameless>();
    assert_eq!(app.screen().count("role:button").unwrap(), 0, "{:?}", app.screen().texts());
}

#[component]
fn Widths() -> impl IntoElement {
    let one = |w: i32| view().w(px(w as f32)).child(multi_select().label("channels").items(vec![SelectItem::new("a", "alpha")]).value(vec!["a".into()]));
    view().children((80..200).map(one))
}

#[test]
fn the_box_is_wide_enough_for_a_finger_beside_a_chip() {
    start::<Widths>();
}
