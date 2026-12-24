//! 0236 ImageGallery: a press opens a plate in the lightbox at its place.

use ely_nsh_shadcn::{ImageGalleryVariant, image_gallery};
use nsh_core::{Size, prelude::*};

use crate::{SCREEN, start, start_desktop};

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

/// Both looks with few and many pictures, in parents as wide as the screen and as wide as their content.
#[component]
fn Widths() -> impl IntoElement {
    let one = move |count: usize, variant: ImageGalleryVariant| {
        image_gallery().label(format!("{variant:?} {count}")).images(vec![SharedString::from("a.png"); count]).captions(names("top rear")).labels(names("open close prev next")).variant(variant)
    };
    let all = [ImageGalleryVariant::Grid, ImageGalleryVariant::Strip].into_iter().flat_map(|v| [1, 9].map(|n| (n, v)));
    view().children(all.flat_map(move |(n, v)| {
        [view().w_full().child(one(n, v)), view().flex_row().child(view().flex_shrink(if v == ImageGalleryVariant::Strip { 1.0 } else { 0.0 }).child(one(n, v)))]
    }))
}

/// Every `step`th width from 200 to 1400 pt settles, up and down, no gallery wider than the screen.
fn sweep(mut app: nsh_testing::Headless, step: usize) {
    for wide in (200..=1400).step_by(step).chain((200..1400).rev().step_by(40)) {
        app.set_viewport(Size::new(px(wide as f32), px(40_000.0))).unwrap();
        assert!(app.settle(), "the app never settled at {wide} pt");
        for look in ["Grid", "Strip"] {
            for count in [1, 9] {
                for nth in 0..2 {
                    let found = app.screen().layout(&format!("label:{look} {count} >> nth={nth}")).unwrap().unwrap().bounds.size.width;
                    assert!(found > px(0.0) && found.0 <= wide as f32 + 0.5, "{look} {count} is {found:?} at {wide} pt");
                }
            }
        }
    }
}

#[test]
fn widths_settle_on_a_phone() {
    sweep(start::<Widths>().0, 23);
}

#[test]
fn widths_settle_on_a_desktop() {
    sweep(start_desktop::<Widths>(), 23);
}

#[test]
#[ignore = "minutes long: every single width"]
fn every_width_settles_on_a_phone() {
    sweep(start::<Widths>().0, 1);
}

#[test]
#[ignore = "minutes long: every single width"]
fn every_width_settles_on_a_desktop() {
    sweep(start_desktop::<Widths>(), 1);
}
