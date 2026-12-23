//! 0091 Logo: the mark is three bars, the middle one shorter; its variant hides the words; screen readers hear the label.

use ely_nsh_shadcn::{LogoVariant, logo};
use nsh_core::{ViewKind, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(logo().mark("ELY-01").tagline("instrument").label("ely console")).child(logo().mark("HIDDEN").label("mark only").variant(LogoVariant::Mark))
}

#[test]
fn mark_look_hides_the_words() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("ELY-01") && app.shows("instrument") && !app.shows("HIDDEN"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("role:image[ely console]").unwrap());
}

#[test]
fn the_mark_is_three_bars() {
    let (app, _) = start::<Probe>();
    let nodes = app.screen().layout_nodes();
    let widths: Vec<f32> = nodes.iter().filter(|n| n.kind == ViewKind::Canvas).map(|n| n.bounds.size.width.0).collect();
    assert_eq!(widths, [16.0, 10.0, 16.0, 16.0, 10.0, 16.0]);
}

#[component]
fn Wordless() -> impl IntoElement {
    view().child(logo().label("ely console"))
}

#[test]
fn a_logo_without_words_is_as_wide_as_its_mark() {
    let (app, _) = start::<Wordless>();
    assert_eq!(app.screen().layout("role:image[ely console]").unwrap().unwrap().bounds.size.width, px(24.0));
}
