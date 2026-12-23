//! 0319 LcdReadout: a press turns the page; the lamp key switches the backlight.

use ely_nsh_shadcn::{LcdReadoutVariant, lcd_readout};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            lcd_readout()
                .label("lcd")
                .lines(vec!["A".into(), "B".into(), "C".into(), "D".into()])
                .labels(vec!["light".into()])
                .on_page(move |i: &u32| said.set(format!("page {i}")))
                .on_backlight(move |on: &bool| said.set(format!("light {on}"))),
        )
}

#[test]
fn pages_and_backlight() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.press("label:lcd: A B").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:page 1"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:lcd: C D").unwrap());
    app.press("label:light").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:light false"), "{:?}", app.screen().texts());
}

#[component]
fn Reflective() -> impl IntoElement {
    view().child(lcd_readout().label("lcd").lines(vec!["A".into()]).variant(LcdReadoutVariant::Reflective))
}

#[test]
fn reflective_cells_are_unlit() {
    let (mut app, _) = start::<Reflective>();
    assert!(app.settle());
    let screen = app.screen();
    let ink = screen.span_style("text:A").unwrap().color.0;
    let cell = screen.layout_nodes().into_iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text == "A")).unwrap().parent;
    let bg = screen.view_style(&format!("view:{cell}")).unwrap().unwrap().background_color;
    assert_ne!(bg, Some(ink), "the character is drawn in its cell's colour");
}
