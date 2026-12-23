//! 0060 Heading: screen readers hear the title as a heading of its level; the count stands after it; a title keeps its words whole on a phone and grows back with its column.

use ely_nsh_shadcn::{HeadingVariant, heading, tokens::text};
use nsh_core::{MountItem, prelude::*};

use crate::{start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(heading().text("routing").index("01"))
        .child(heading().text("projects").variant(HeadingVariant::Title))
        .child(heading().text("Arrival").index("01").variant(HeadingVariant::Display))
        .child(heading().text("Substation 4").index("Power Outage").variant(HeadingVariant::Display))
        .child(heading().text("Interconnector").variant(HeadingVariant::Display))
}

#[test]
fn it_reads_as_a_heading() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("routing") && app.shows("01"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("role:header[routing]").unwrap());
    let level = |name: &str| app.screen().accessibility_level(&format!("role:header[{name}]")).unwrap();
    assert_eq!((level("routing"), level("projects"), level("Arrival")), (Some(2), Some(1), Some(1)));
}

#[test]
fn a_display_number_sits_beside_its_title_until_the_title_would_not_fit() {
    let (app, _) = start::<Probe>();
    let nodes = app.screen().layout_nodes();
    let top = |s: &str| nodes.iter().filter(|n| n.text.as_ref().is_some_and(|t| t.text.text == s)).map(|n| n.bounds.origin.y).last().unwrap_or_else(|| panic!("no {s:?}"));
    assert_eq!(top("Arrival"), top("01"));
    assert!(top("Power Outage") > top("Substation 4"), "{} {}", top("Power Outage").0, top("Substation 4").0);
}

#[component]
fn Narrow() -> impl IntoElement {
    view().w(px(160.0)).child(heading().text("Internationalization").index("12").variant(HeadingVariant::Title))
}

#[test]
fn a_word_wider_than_its_column_shrinks_the_title() {
    let app = start_desktop::<Narrow>();
    let size = app.screen().span_style("text:Internationalization").unwrap().font_size;
    // Headless, a character is 0.55 of its font size wide, and the title's tracking pulls each closer.
    let width = size.0 * (0.55 + text::H1.tracking) * "Internationalization".len() as f32;
    assert!(size < text::H1.size && (155.0..=160.5).contains(&width), "{width} at {size:?}");
}

/// A heading as wide as its word, in a column whose width the test changes.
#[component]
fn Column() -> impl IntoElement {
    let room = signal(370.0_f32);
    view()
        .child(view().w(move || px(room.get())).items_start().child(heading().text("Observability").variant(HeadingVariant::Title)))
        .child(ely_nsh_shadcn::button().label("squeeze").on_press(move || room.set(120.0)))
        .child(ely_nsh_shadcn::button().label("widen").on_press(move || room.set(370.0)))
}

#[test]
fn a_title_shrinks_with_its_column_and_grows_back_in_one_step() {
    let (mut app, seen) = start::<Column>();
    let word = "text:Observability";
    let size = |app: &nsh_testing::Headless| app.screen().span_style(word).unwrap().font_size;
    app.press("squeeze").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(size(&app) < text::H1.size);
    let id = app.screen().id(word).unwrap();
    seen.lock().unwrap().clear();
    app.press("widen").unwrap();
    assert!(app.settle());
    assert_eq!(size(&app), text::H1.size);
    let steps = seen.lock().unwrap().iter().filter(|item| matches!(item, MountItem::Text { id: of, .. } if *of == id)).count();
    assert_eq!(steps, 1, "its size follows the width it measures, which follows its size");
}

#[component]
fn Spaceless() -> impl IntoElement {
    view().w(px(160.0)).child(heading().text("每个分支都有自己的预览部署地址").variant(HeadingVariant::Title))
}

#[component]
fn Mixed() -> impl IntoElement {
    view()
        .w(px(160.0))
        .child(heading().text("Deployment部署").variant(HeadingVariant::Title))
        .child(heading().text("部署Deployment").variant(HeadingVariant::Title))
        .child(heading().text("「Deploy」，部署").variant(HeadingVariant::Title))
}

#[test]
fn a_word_beside_another_script_does_not_shrink_the_title() {
    let app = start_desktop::<Mixed>();
    for title in ["Deployment部署", "部署Deployment", "「Deploy」，部署"] {
        assert_eq!(app.screen().span_style(&format!("text:{title}")).unwrap().font_size, text::H1.size, "{title}");
    }
}

#[test]
fn a_title_in_a_script_without_spaces_wraps_at_full_size() {
    let app = start_desktop::<Spaceless>();
    assert_eq!(app.screen().span_style("text:/每个分支/").unwrap().font_size, text::H1.size);
}
