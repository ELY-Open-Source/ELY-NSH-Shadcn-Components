//! 0198 Overlay: it covers the region while open; its cancel key reports.

use ely_nsh_shadcn::{overlay};
use nsh_core::{NodeId, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view().child(overlay().open(true).message("calibrating").detail("keep cables in").dismiss("stop").on_dismiss(move || said.set("dismiss".into())).child(text("region"))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn it_works() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("CALIBRATING") && app.shows("region"), "{:?}", app.screen().texts());
    app.press("STOP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:dismiss"), "{:?}", app.screen().texts());
}

#[test]
fn the_first_tab_reaches_its_dismiss_button_not_the_scrim() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("enter").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:dismiss"), "{:?}", app.screen().texts());
}

#[component]
fn Short() -> impl IntoElement {
    view().child(overlay().open(true).message("held").detail("contains flashing light test patterns").dismiss("show").child(text("post"))).child(text("next"))
}

#[test]
fn the_region_holds_its_card() {
    let (mut app, _) = start::<Short>();
    assert!(app.settle());
    let nodes = app.screen().layout_nodes();
    let bottom = |id: NodeId| nodes.iter().find(|n| n.id == id).map(|n| n.bounds.origin.y + n.bounds.size.height).unwrap();
    let top = |id: NodeId| nodes.iter().find(|n| n.id == id).map(|n| n.bounds.origin.y).unwrap();
    let (card, next) = (app.screen().id("role:alert").unwrap(), app.screen().id("text:next").unwrap());
    assert!(bottom(card) <= top(next), "the card ends at {:?}, below the next view at {:?}", bottom(card), top(next));
}
