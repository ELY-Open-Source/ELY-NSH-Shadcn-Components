//! 0188 Lightbox: the next key and the left arrow step through the pictures.

use ely_nsh_shadcn::{lightbox};
use nsh_core::prelude::*;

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
