//! 0087 Image: screen readers hear the alt text; a source that fails shows the fallback words, an empty one shows them without loading, a new one loads again.

use ely_nsh_shadcn::image;
use nsh_core::{ViewKind, prelude::*};
use nsh_testing::Headless;

use crate::start;

fn pictures(app: &Headless) -> usize {
    app.screen().layout_nodes().iter().filter(|n| n.kind == ViewKind::Image).count()
}

#[component]
fn Probe() -> impl IntoElement {
    let src = signal(SharedString::from("asset:/missing.png"));
    view()
        .child(image().src(src).alt("front panel").caption("chassis").fallback("no signal"))
        .child(view().focusable(false).on_press(move || src.set("asset:/other.png".into())).p(px(16.0)).child(text("another")))
}

#[test]
fn reads_the_alt_and_fails_loudly() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("role:image[front panel]").unwrap());
    assert!(app.shows("chassis") && !app.shows("no signal"), "{:?}", app.screen().texts());
    app.fail_images("asset:/missing.png").unwrap();
    assert!(app.shows("no signal"), "{:?}", app.screen().texts());
    assert_eq!(pictures(&app), 0);
    app.press("text:another").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.shows("no signal"), "{:?}", app.screen().texts());
    assert_eq!(pictures(&app), 1, "a new source loads after a failure");
}

#[component]
fn Empty() -> impl IntoElement {
    view().child(image().src("").alt("back panel").fallback("not taken")).child(image().src("asset:/a.png"))
}

#[test]
fn an_empty_source_shows_the_fallback_without_loading() {
    let (app, _) = start::<Empty>();
    assert!(app.shows("not taken"), "{:?}", app.screen().texts());
    assert_eq!(pictures(&app), 1, "only the second has a source");
}

#[test]
fn a_picture_without_alt_is_hidden_from_screen_readers() {
    let (app, _) = start::<Empty>();
    assert_eq!(app.screen().count("role:image"), Ok(1));
}
