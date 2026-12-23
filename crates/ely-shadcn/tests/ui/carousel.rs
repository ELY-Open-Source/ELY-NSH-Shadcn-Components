//! 0235 Carousel: the next key moves a slide on and the counter follows.

use ely_nsh_shadcn::{CarouselVariant, carousel};
use nsh_core::{Size, prelude::*};

use crate::{SCREEN, start, start_desktop};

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
    assert!(app.shows("1 / 3"), "{:?}", app.screen().texts());
    app.press("label:next").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:slide 1") && app.shows("2 / 3"), "{:?}", app.screen().texts());
}

#[component]
fn Hugged() -> impl IntoElement {
    view().flex_row().child(view().flex_shrink_0().child(carousel().label("views").images(names("a.png b.png"))))
}

#[test]
fn a_parent_as_wide_as_its_content_stays_on_the_screen() {
    let (app, _) = start::<Hugged>();
    let wide = app.screen().layout("label:views").unwrap().unwrap().bounds.size.width;
    assert!(wide > px(0.0) && wide <= SCREEN.width, "{wide:?}");
}

/// How many pictures: bars at every width, at some and at none.
const COUNTS: [usize; 3] = [2, 8, 40];

/// Both looks with few, some and many pictures, in parents as wide as the screen and as wide as their content.
#[component]
fn Widths() -> impl IntoElement {
    let labels = || vec![SharedString::from("prev"), "next".into(), "slide {index} of {count}".into()];
    let one = move |count: usize, variant: CarouselVariant| {
        carousel().label(format!("{variant:?} {count}")).images(vec![SharedString::from("a.png"); count]).captions(names("front rear")).labels(labels()).variant(variant)
    };
    let all = [CarouselVariant::Default, CarouselVariant::Peek].into_iter().flat_map(|v| COUNTS.map(|n| (n, v)));
    view().children(all.flat_map(move |(n, v)| {
        [view().w_full().child(one(n, v)), view().flex_row().child(view().flex_shrink_0().child(one(n, v)))]
    }))
}

/// Every `step`th width from 200 to 1400 pt settles, up and down, no carousel wider than the screen and no bar under `least`.
fn sweep(mut app: nsh_testing::Headless, least: f32, step: usize) {
    app.set_viewport(Size::new(px(200.0), px(40_000.0))).unwrap();
    assert!(app.settle(), "the app never settled at 200 pt");
    let names = ["Default", "Peek"].into_iter().flat_map(|look| COUNTS.map(|n| format!("label:{look} {n}"))).flat_map(|name| [0, 1].map(|nth| format!("{name} >> nth={nth}")));
    let all: Vec<_> = names.map(|name| (app.screen().id(&name).unwrap(), name)).collect();
    let mut bars = 0;
    for wide in (200..=1400).step_by(step).chain((200..1400).rev().step_by(40)) {
        app.set_viewport(Size::new(px(wide as f32), px(40_000.0))).unwrap();
        assert!(app.settle(), "the app never settled at {wide} pt");
        let nodes = app.screen().layout_nodes();
        for (id, name) in &all {
            let found = nodes.iter().find(|n| n.id == *id).unwrap().bounds.size.width;
            assert!(found > px(0.0) && found.0 <= wide as f32 + 0.5, "{name} is {found:?} at {wide} pt");
        }
        for n in COUNTS {
            let bar = format!("label:slide 1 of {n} >> nth=0");
            if app.screen().matches(&bar).unwrap() {
                bars += 1;
                let id = app.screen().id(&bar).unwrap();
                let found = nodes.iter().find(|n| n.id == id).unwrap().bounds.size.width;
                assert!(found.0 >= least, "a bar of {n} is {found:?} at {wide} pt");
            }
        }
    }
    assert!(bars > 0, "no bar was ever measured");
}

#[test]
fn widths_settle_on_a_phone() {
    sweep(start::<Widths>().0, 44.0, 23);
}

#[test]
fn widths_settle_on_a_desktop() {
    sweep(start_desktop::<Widths>(), 12.0, 23);
}

#[test]
#[ignore = "minutes long: every single width"]
fn every_width_settles_on_a_phone() {
    sweep(start::<Widths>().0, 44.0, 1);
}

#[test]
#[ignore = "minutes long: every single width"]
fn every_width_settles_on_a_desktop() {
    sweep(start_desktop::<Widths>(), 12.0, 1);
}
