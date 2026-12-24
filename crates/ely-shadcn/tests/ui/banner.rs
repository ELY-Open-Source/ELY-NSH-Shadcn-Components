//! 0192 Banner: the action and close keys report.

use ely_nsh_shadcn::{BannerVariant, banner};
use nsh_core::{Size, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view().child(banner().message("firmware ready").action("update").dismiss("close banner").on_action(move || said.set("action".into())).on_dismiss(move || said.set("dismiss".into()))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn it_works() {
    let (mut app, _) = start::<Probe>();
    app.press("label:update").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:action"), "{:?}", app.screen().texts());
    app.press("label:close banner").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:dismiss"), "{:?}", app.screen().texts());
}

const LONG: &str = "The bench has used ninety percent of the minutes it was given for this month";

#[component]
fn Long() -> impl IntoElement {
    view().children([BannerVariant::Default, BannerVariant::Warning].map(|v| banner().message(LONG).action("update").dismiss(format!("close {v:?}")).variant(v)))
}

#[test]
fn a_long_message_wraps_before_the_close_button() {
    let (mut app, _) = start::<Long>();
    for wide in [320.0, 390.0, 1200.0] {
        app.set_viewport(Size::new(px(wide), px(844.0))).unwrap();
        assert!(app.settle(), "the app never settled at {wide} pt");
        for (nth, look) in ["Default", "Warning"].into_iter().enumerate() {
            let words = app.screen().layout(&format!("text:{LONG} >> nth={nth}")).unwrap().unwrap().bounds;
            let close = app.screen().layout(&format!("label:close {look}")).unwrap().unwrap().bounds;
            assert!(words.origin.x.0 >= 0.0 && words.origin.x.0 + words.size.width.0 <= close.origin.x.0, "{look}: {words:?} under {close:?} at {wide} pt");
        }
    }
}
