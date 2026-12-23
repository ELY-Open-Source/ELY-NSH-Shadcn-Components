//! 0035 ListBox: a press on a row chooses it; group headings and disabled options take no choice; the chosen row looks chosen while focused.

use ely_nsh_shadcn::list_box;
use ely_nsh_shadcn::SelectItem;
use nsh_core::prelude::*;

use crate::{start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let (value, acted) = (signal(String::from("none")), signal(String::new()));
    view()
        .child(
            list_box()
                .label("presets")
                .items(vec![SelectItem::new("a", "alpha").group("factory"), SelectItem::new("b", "beta").group("user"), SelectItem::new("c", "gamma").group("user").disabled(true), SelectItem::new("d", "delta").group("user")])
                .on_change(move |v: &String| value.set(v.clone()))
                .on_action(move |v: &String| acted.set(v.clone())),
        )
        .child(text(move || format!("value:{} acted:{}", value.get(), acted.get())))
}

#[test]
fn a_press_chooses_a_row_not_a_heading() {
    let (mut app, _) = start::<Probe>();
    assert!(app.press("label:user").is_err(), "a heading takes a press");
    assert!(app.press("label:gamma").is_err(), "a disabled option takes a press");
    app.press("label:beta").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:b acted:"), "{:?}", app.screen().texts());
}

#[test]
fn arrows_pass_over_a_disabled_option_and_return_acts() {
    let mut app = start_desktop::<Probe>();
    app.press("label:beta").unwrap();
    app.press_key("down").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:d acted:d"), "{:?}", app.screen().texts());
}

#[component]
fn Chosen() -> impl IntoElement {
    view()
        .child(list_box().label("presets").items(vec![SelectItem::new("a", "alpha"), SelectItem::new("b", "beta")]).value(Some(SharedString::from("b"))))
        .child(list_box().label("banks").items(vec![SelectItem::new("c", "gamma"), SelectItem::new("d", "delta")]).value(Some(SharedString::from("d"))))
}

#[test]
fn the_chosen_row_looks_chosen_while_focused() {
    let mut app = start_desktop::<Chosen>();
    app.press_key("tab").unwrap();
    app.press_key("up").unwrap();
    app.press_key("down").unwrap();
    assert!(app.settle());
    let screen = app.screen();
    let fill = |name: &str| screen.view_style(&format!("view:{}", screen.press_target(&format!("label:{name}")).unwrap().unwrap())).unwrap().unwrap().background_color;
    assert_eq!(fill("beta"), fill("delta"), "the focused chosen row looks unlike the other list's");
    assert_ne!(fill("beta"), fill("alpha"), "the chosen row looks like the others");
}

#[test]
fn a_rows_check_stands_at_its_right() {
    let app = start_desktop::<Chosen>();
    let nodes = app.screen().layout_nodes();
    let row = nodes.iter().find(|n| n.id == app.screen().press_target("label:beta").unwrap().unwrap()).unwrap().bounds;
    let right = |b: Bounds<Points>| b.origin.x.0 + b.size.width.0;
    let check = nodes.iter().filter(|n| n.kind == nsh_core::ViewKind::Canvas && n.bounds.origin.y >= row.origin.y && n.bounds.origin.y < row.origin.y + row.size.height).map(|n| right(n.bounds)).fold(0.0, f32::max);
    assert!(right(row) - check <= 9.0, "the check ends {} pt from the row's end", right(row) - check);
}
