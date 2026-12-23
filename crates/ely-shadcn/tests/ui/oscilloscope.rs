//! 0344 Oscilloscope: an image named by its label, drawn from its samples.

use ely_nsh_shadcn::{Size, oscilloscope};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let samples: Vec<f32> = (0..32).map(|i| (i as f32 / 32.0 * std::f32::consts::TAU).sin()).collect();
    view().child(oscilloscope().samples(samples).rate(1.0).label("scope"))
}

#[test]
fn it_is_an_image_named_by_its_label() {
    let (app, _) = start::<Probe>();
    assert_eq!(app.screen().count("role:image[scope]"), Ok(1));
}

#[component]
fn Large() -> impl IntoElement {
    oscilloscope().label("scope").size(Size::Large)
}

#[test]
fn the_largest_fits_the_narrowest_phone() {
    let (app, _) = start::<Large>();
    assert!(app.screen().layout("role:image[scope]").unwrap().unwrap().bounds.size.width <= px(320.0));
}
