//! 0014 TextArea: lines go in, the count follows them, stands out near the limit and stops at it; an empty growing box is as tall as a text field.

use ely_nsh_shadcn::{TextAreaVariant, text_area, text_field};
use nsh_core::prelude::*;

use crate::{start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let typed = signal(String::new());
    view()
        .child(text_area().label("notes").max(10_u32).on_change(move |t: &String| typed.set(t.clone())))
        .child(text(move || format!("typed:{}", typed.get().replace('\n', "|"))))
}

#[test]
fn lines_are_counted_up_to_the_limit() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:notes", "ab\ncd").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("typed:ab|cd"));
    assert!(app.shows("5 / 10"));
    app.type_text("label:notes", "efghijkl").unwrap();
    assert!(app.settle());
    assert!(app.shows("10 / 10"));
}

#[component]
fn Wrong() -> impl IntoElement {
    view().child(text_area().label("notes").hint("say what changed").invalid(true)).child(text_area().label("reply").variant(TextAreaVariant::Grow)).child(text_field().label("name"))
}

#[test]
fn an_invalid_box_says_so_and_shows_its_error() {
    let (app, _) = start::<Wrong>();
    assert!(app.screen().accessibility_state("label:notes").unwrap().invalid);
    assert!(app.shows("say what changed") && !app.shows("0 / 0"), "{:?}", app.screen().texts());
}

#[test]
fn an_empty_growing_box_is_as_tall_as_a_text_field() {
    let app = start_desktop::<Wrong>();
    let nodes = app.screen().layout_nodes();
    let box_of = |label: &str| {
        let input = nodes.iter().find(|n| n.id == app.screen().id(&format!("label:{label}")).unwrap()).unwrap();
        nodes.iter().find(|n| n.id == input.parent).unwrap().bounds.size.height
    };
    assert_eq!(box_of("reply"), box_of("name"));
}

#[test]
fn the_count_stands_out_near_the_limit() {
    let (mut app, _) = start::<Probe>();
    let count = |app: &nsh_testing::Headless, words: &str| {
        let nodes = app.screen().layout_nodes();
        let laid = nodes.iter().filter_map(|n| n.text.as_ref()).find(|t| t.text.text == words).unwrap();
        laid.text.spans[0].style.font_weight
    };
    app.type_text("label:notes", "abcdefgh").unwrap();
    assert!(app.settle());
    let calm = count(&app, "8 / 10");
    app.type_text("label:notes", "i").unwrap();
    assert!(app.settle());
    assert_ne!(count(&app, "9 / 10"), calm);
}
