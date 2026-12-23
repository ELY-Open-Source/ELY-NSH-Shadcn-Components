//! 0235 Carousel: the next key moves a slide on and the counter follows.

use ely_nsh_shadcn::{CarouselVariant, carousel};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let at = signal(0_u32);
    view()
        .w(px(360.0))
        .child(carousel().label("views").images(names("a.png b.png c.png")).captions(names("front rear deck")).value(at).labels(vec!["prev".into(), "next".into(), "slide {index} of {count}".into()]).on_change(move |i: &u32| {
            at.set(*i);
            said.set(format!("slide {i}"));
        }))
        .child(carousel().label("peek").images(names("a.png")).variant(CarouselVariant::Peek))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn the_next_key_moves_on() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("01 / 03"), "{:?}", app.screen().texts());
    app.press("label:next").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:slide 1") && app.shows("02 / 03"), "{:?}", app.screen().texts());
}
