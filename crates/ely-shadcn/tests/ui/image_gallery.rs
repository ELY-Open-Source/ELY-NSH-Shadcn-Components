//! 0236 ImageGallery: a press opens a plate in the lightbox at its place.

use ely_nsh_shadcn::{ImageGalleryVariant, image_gallery};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .w(px(360.0))
        .child(image_gallery().label("plates").images(names("a.png b.png")).captions(names("top rear")).labels(names("open close prev next")).on_open(move |i: &u32| said.set(format!("open {i}"))))
        .child(image_gallery().label("strip").images(names("a.png")).variant(ImageGalleryVariant::Strip))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_press_opens_the_lightbox() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("01") && app.shows("02"), "{:?}", app.screen().texts());
    app.press("label:open: rear").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:open 1") && app.shows("2 / 2"), "{:?}", app.screen().texts());
}
