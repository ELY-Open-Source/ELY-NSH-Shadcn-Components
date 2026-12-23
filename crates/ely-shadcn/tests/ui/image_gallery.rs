//! 0236 ImageGallery: a press opens a plate in the lightbox at its place.

use ely_nsh_shadcn::{ImageGalleryVariant, image_gallery};
use nsh_core::prelude::*;

use crate::{SCREEN, start};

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
    assert!(app.shows("top") && app.shows("rear") && app.screen().matches("label:open: top").unwrap(), "{:?}", app.screen().texts());
    app.press("label:open: rear").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:open 1") && app.shows("2 / 2"), "{:?}", app.screen().texts());
}

#[component]
fn Hugged() -> impl IntoElement {
    view().flex_row().child(view().flex_shrink_0().child(image_gallery().label("plates").images(names("a.png b.png"))))
}

#[test]
fn a_parent_as_wide_as_its_content_stays_on_the_screen() {
    let (app, _) = start::<Hugged>();
    let wide = app.screen().layout("label:plates").unwrap().unwrap().bounds.size.width;
    assert!(wide > px(0.0) && wide <= SCREEN.width, "{wide:?}");
}
