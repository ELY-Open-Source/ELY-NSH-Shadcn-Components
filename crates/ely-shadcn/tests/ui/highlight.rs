//! 0069 Highlight: the paragraph keeps its words whole while matches are marked in heavier type, whatever their case or the form of a letter.

use ely_nsh_shadcn::{highlight, tokens::text};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(highlight().text("Clock to bus, then clock sync.").query("clock"))
}

#[test]
fn the_paragraph_reads_whole() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("Clock to bus, then clock sync."), "{:?}", app.screen().texts());
}

#[test]
fn every_match_is_heavier_than_the_words_around_it() {
    let (app, _) = start::<Probe>();
    let weight = |words: &str| app.screen().span_style(&format!("text:/{words}/")).unwrap().font_weight;
    let (first, second, rest) = (weight("^Clock"), weight("clock"), weight("bus"));
    assert_eq!((first, second), (text::LABEL.weight, text::LABEL.weight));
    assert_eq!(rest, text::BODY.weight);
}

#[component]
fn Edges() -> impl IntoElement {
    view()
        .child(highlight().text("no query"))
        .child(highlight().text("no match").query("zebra"))
        .child(highlight().text("İzmir region").query("region"))
        .child(highlight().text("aaa").query("aa"))
        .child(highlight().query("empty text"))
}

#[test]
fn text_survives_every_query() {
    let (app, _) = start::<Edges>();
    for words in ["no query", "no match", "İzmir region", "aaa"] {
        assert!(app.shows(words), "{words}: {:?}", app.screen().texts());
    }
    let weight = app.screen().span_style("text:/region/").unwrap().font_weight;
    assert_eq!(weight, text::LABEL.weight, "a letter whose lower case is longer hides the match after it");
}

#[component]
fn Greek() -> impl IntoElement {
    view()
        .child(highlight().text("ΟΔΟΣ ΕΝΑ").query("ΟΣ"))
        .child(highlight().text("οδος δυο").query("οσ"))
        .child(highlight().text("οσα τρια").query("ΟΣ"))
}

#[test]
fn a_sigma_is_found_in_each_of_its_forms() {
    let (app, _) = start::<Greek>();
    for run in ["ΟΣ", "ος", "οσ"] {
        let mark = app.screen().span_style(&format!("text:{run}"));
        assert_eq!(mark.map(|style| style.font_weight), Ok(text::LABEL.weight), "{run} is not marked");
    }
}
