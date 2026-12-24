//! 0181 Dialog: shown while open, closed by Escape and by the backdrop.

use ely_nsh_shadcn::{button, dialog};
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let open = signal(false);
    let closed = signal(0);
    view()
        .child(button().label("open").on_press(move || open.set(true)))
        .child(text(move || format!("closed:{}", closed.get())))
        .child(dialog().open(move || open.get()).title("delete record").on_close(move || {
            open.set(false);
            closed.update(|n| *n += 1);
        }).child(text("body")))
}

#[test]
fn it_shows_its_title_and_body_while_open() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.shows("body"));
    app.press("open").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("delete record") && app.shows("body"), "{:?}", app.screen().texts());
}

#[test]
fn escape_asks_it_to_close() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press("open").unwrap();
    assert!(app.settle());
    app.press_key("escape").unwrap();
    assert!(app.settle());
    assert!(app.shows("closed:1") && !app.shows("body"), "{:?}", app.screen().texts());
}

#[component]
fn ButtonProbe() -> impl IntoElement {
    let open = signal(true);
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(dialog().open(move || open.get()).title("rename").on_close(move || open.set(false)).child(button().label("keep").on_press(move || said.set("keep".into()))))
}

#[test]
fn the_first_tab_reaches_a_button_not_the_panel() {
    let (mut app, _) = start::<ButtonProbe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    assert!(app.settle());
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("enter").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:keep"), "{:?}", app.screen().texts());
}

const LONG: &str = "Delete the bench and every one of the runs it has kept since";

#[component]
fn Long() -> impl IntoElement {
    ely_nsh_shadcn::dialog().open(true).title(LONG).close("shut")
}

#[test]
fn a_long_title_ends_before_the_close_button() {
    let (mut app, _) = start::<Long>();
    for wide in [320.0, 390.0, 1200.0] {
        app.set_viewport(nsh_core::Size::new(px(wide), px(844.0))).unwrap();
        assert!(app.settle(), "the app never settled at {wide} pt");
        let title = app.screen().layout(&format!("text:{LONG}")).unwrap().unwrap().bounds;
        let close = app.screen().layout("label:shut").unwrap().unwrap().bounds;
        assert!(title.origin.x.0 + title.size.width.0 <= close.origin.x.0, "{title:?} under {close:?} at {wide} pt");
    }
}
