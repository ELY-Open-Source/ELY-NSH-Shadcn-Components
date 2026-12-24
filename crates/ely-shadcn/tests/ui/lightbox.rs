//! 0188 Lightbox: the next key and the left arrow step through the pictures.

use ely_nsh_shadcn::{lightbox};
use nsh_core::{Size, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view().child(lightbox().open(true).images(vec!["asset:/gallery/assets/site-store.webp".into(), "asset:/gallery/assets/site-docs.webp".into()]).captions(vec!["front".into(), "rear".into()]).controls(vec!["prev".into(), "next".into(), "close".into()]).counter("{n} of {total}").on_change(move |i: &u32| said.set(format!("at {i}")))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn it_works() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("1 of 2"), "{:?}", app.screen().texts());
    app.press("label:next").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("2 of 2") && app.shows("said:at 1"), "{:?}", app.screen().texts());
    app.press_key("left").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("1 of 2"), "{:?}", app.screen().texts());
}

#[test]
fn the_picture_shrinks_with_the_screen() {
    let (mut app, _) = start::<Probe>();
    for (wide, high) in [(1200.0, 900.0), (800.0, 600.0), (320.0, 568.0), (568.0, 320.0)] {
        app.set_viewport(Size::new(px(wide), px(high))).unwrap();
        assert!(app.settle(), "the app never settled at {wide} by {high} pt");
        let found = app.screen().layout("role:image").unwrap().unwrap().bounds;
        assert!(found.size.width.0 > 0.0 && found.size.width.0 <= wide && found.origin.y.0 >= 0.0 && found.origin.y.0 + found.size.height.0 <= high, "{found:?} at {wide} by {high} pt");
    }
}
