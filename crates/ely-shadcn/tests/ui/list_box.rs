//! 0035 ListBox: a press on a row chooses it; group headings take no choice; the chosen row keeps its ink while focused.

use ely_nsh_shadcn::list_box;
use ely_nsh_shadcn::SelectItem;
use nsh_core::prelude::*;

use crate::{start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(String::from("none"));
    view()
        .child(
            list_box()
                .label("presets")
                .items(vec![SelectItem::new("a", "alpha").group("factory"), SelectItem::new("b", "beta").group("user")])
                .on_change(move |v: &String| value.set(v.clone())),
        )
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn a_press_chooses_a_row_not_a_heading() {
    let (mut app, _) = start::<Probe>();
    assert!(app.press("label:user").is_err(), "a heading takes a press");
    app.press("label:beta").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:b"), "{:?}", app.screen().texts());
}

#[component]
fn Chosen() -> impl IntoElement {
    view()
        .child(list_box().label("presets").items(vec![SelectItem::new("a", "alpha"), SelectItem::new("b", "beta")]).value(Some(SharedString::from("b"))))
        .child(list_box().label("banks").items(vec![SelectItem::new("c", "gamma"), SelectItem::new("d", "delta")]).value(Some(SharedString::from("d"))))
}

#[test]
fn the_chosen_row_keeps_its_ink_while_focused() {
    let mut app = start_desktop::<Chosen>();
    app.press_key("tab").unwrap();
    app.press_key("up").unwrap();
    app.press_key("down").unwrap();
    assert!(app.settle());
    let screen = app.screen();
    let fill = |name: &str| screen.view_style(&format!("view:{}", screen.press_target(&format!("label:{name}")).unwrap().unwrap())).unwrap().unwrap().background_color;
    assert_eq!(fill("beta"), fill("delta"), "the focused chosen row turns gray under its paper text");
}
