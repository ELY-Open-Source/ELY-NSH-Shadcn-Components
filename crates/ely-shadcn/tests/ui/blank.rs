//! Controls whose optional names are a single space are not there, or take the name of what they belong to.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::*;
use nsh_core::{prelude::*, time::Clock};

use crate::{closed_controls, start, start_on};

/// `n` words that say nothing.
fn blanks(n: usize) -> Vec<SharedString> {
    vec![" ".into(); n]
}

#[component]
fn Fields() -> impl IntoElement {
    let items = || vec![SelectItem::new("a", "alpha"), SelectItem::new("b", "beta")];
    let mut words = TransferListWords::default();
    (words.add, words.remove, words.add_all, words.remove_all, words.search) = (" ".into(), " ".into(), " ".into(), " ".into(), " ".into());
    view()
        .child(search_field().label("a").value("x").clear(" "))
        .child(select().label("b").items(items()).value(Some(SharedString::from("a"))).clear(" "))
        .child(combobox().label("c").items(items()).search(" "))
        .child(multi_select().label("d").items(items()).value(vec!["a".into()]).words(blanks(4)))
        .child(tag_input().label("e").tags(vec!["x".into()]).remove(" "))
        .child(transfer_list().items(vec!["x".into()]).words(words))
        .child(color_swatch_picker().label("f").names(blanks(3)))
        .child(icon_picker().label("g").names(blanks(3)).search(" ").empty("none"))
}

#[component]
fn Levels() -> impl IntoElement {
    view()
        .child(cascader().label("h").items(vec![TreeItem::new("n", "north").child(TreeItem::new("s", "south"))]).back(" "))
}

#[component]
fn Dates() -> impl IntoElement {
    view()
        .child(date_picker().label("a").value("2026-12-09").words(blanks(5)))
        .child(date_picker().label("b"))
        .child(timezone_picker().label("c").zones(vec![vec!["utc".into(), "+00:00".into()]]).value(Some(SharedString::from("utc"))).words(blanks(3)))
}

#[test]
fn a_field_has_no_button_without_words_for_it() {
    let (app, _) = start::<Fields>();
    assert_eq!(app.screen().count("role:radio").unwrap(), 0, "{:?}", app.screen().texts());
}

#[test]
fn a_date_has_no_button_without_words_for_it_and_no_words_of_its_own() {
    let (app, _) = start::<Dates>();
    assert!(!app.shows("YYYY-MM-DD"), "{:?}", app.screen().texts());
}

#[test]
fn a_way_back_without_words_is_named_by_its_level() {
    let (mut app, _) = start::<Levels>();
    app.press("label:h").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:north").unwrap();
    assert!(app.settle());
    assert!(app.screen().matches("role:button[north]").unwrap(), "{:?}", app.screen().texts());
}

/// The names of two choices, the first of which says nothing.
fn choices() -> Vec<SharedString> {
    vec![" ".into(), "beta".into()]
}

/// `C` with the box called `box` open, whose nameless controls are listed.
fn opened<C: nsh_core::element::Component>() -> Vec<String>
where
    C::Props: Default,
{
    let (mut app, seen) = start::<C>();
    app.press("label:box").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("beta"), "{:?}", app.screen().texts());
    closed_controls(&mut app, &seen, "shift+tab")
}

#[component]
fn Radios() -> impl IntoElement {
    view().child(radio_group().label("a").items(choices()).value(1_u32)).child(segmented_control().label("b").items(choices()).value(1_u32))
}

#[test]
fn a_radio_without_a_name_is_not_there_and_the_others_keep_their_places() {
    let (app, _) = start::<Radios>();
    assert_eq!(app.screen().count("role:radio").unwrap(), 2, "{:?}", app.screen().texts());
    for at in 0..2 {
        assert_eq!(app.screen().accessibility_state(&format!("role:radio >> nth={at}")).unwrap().checked, Some(nsh_core::Checked::True));
    }
}

#[component]
fn Transfer() -> impl IntoElement {
    view().child(transfer_list().items(choices()))
}

#[test]
fn a_row_without_a_name_is_not_there() {
    let (app, _) = start::<Transfer>();
    assert_eq!(app.screen().count("role:checkbox").unwrap(), 1, "{:?}", app.screen().texts());
}

fn options() -> Vec<SelectItem> {
    vec![SelectItem::new("a", " "), SelectItem::new("b", "beta"), SelectItem::new("c", "gamma")]
}

#[component]
fn OneOf() -> impl IntoElement {
    view().child(select().label("box").items(options()))
}

#[component]
fn Found() -> impl IntoElement {
    view().child(combobox().label("box").items(options()))
}

#[component]
fn Several() -> impl IntoElement {
    view().child(multi_select().label("box").items(options()))
}

#[component]
fn Zones() -> impl IntoElement {
    view().child(timezone_picker().label("box").zones(vec![vec![" ".into()], vec!["beta".into()], vec!["gamma".into()]]))
}

#[component]
fn Branches() -> impl IntoElement {
    view().child(cascader().label("box").items(vec![TreeItem::new("a", " "), TreeItem::new("b", "beta")]))
}

#[test]
fn a_choice_without_a_name_is_not_in_the_list() {
    let lists = [("select", opened::<OneOf>()), ("combobox", opened::<Found>()), ("multi select", opened::<Several>()), ("timezone picker", opened::<Zones>()), ("cascader", opened::<Branches>())];
    let bad: Vec<_> = lists.iter().filter(|(_, closed)| !closed.is_empty()).collect();
    assert!(bad.is_empty(), "{bad:?}");
}

#[component]
fn Leaves() -> impl IntoElement {
    let hidden = TreeItem::new("c", " ").child(TreeItem::new("d", "delta"));
    view().child(tree_select().label("box").items(vec![TreeItem::new("a", " "), TreeItem::new("b", "beta"), hidden]).value(Some(SharedString::from("a"))).placeholder("pick"))
}

#[test]
fn a_tree_has_no_row_without_a_name_and_shows_none_as_chosen() {
    let (app, _) = start::<Leaves>();
    assert!(app.shows("pick"), "{:?}", app.screen().texts());
    let closed = opened::<Leaves>();
    assert!(closed.is_empty(), "{closed:?}");
}

#[component]
fn Losing() -> impl IntoElement {
    let minutes = signal(0);
    set_interval(Duration::from_secs(60), move || minutes.update(|n| *n += 1));
    let items = move || vec![TreeItem::new("p", if minutes.get() == 1 { " " } else { "north" }).child(TreeItem::new("q", "quay")), TreeItem::new("s", "beta")];
    view().child(cascader().label("box").items(Prop::bind(items)).placeholder("pick"))
}

#[test]
fn a_level_whose_parent_loses_its_name_goes_and_does_not_come_back() {
    let (mut app, seen) = start_on::<Losing>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.press("label:box").unwrap();
    assert!(app.settle());
    app.press("label:north").unwrap();
    assert!(app.settle());
    assert!(app.shows("quay"));
    for _ in 0..2 {
        app.run_for(Duration::from_secs(60)).unwrap();
        assert!(app.settle());
        assert!(app.shows("beta") && !app.shows("quay"), "{:?}", app.screen().texts());
        let closed = closed_controls(&mut app, &seen, "shift+tab");
        assert!(closed.is_empty(), "{closed:?}");
    }
}

#[component]
fn Orphan() -> impl IntoElement {
    view().child(cascader().label("box").items(vec![TreeItem::new("p", " ").child(TreeItem::new("q", "quay")), TreeItem::new("s", "beta")]).value(vec!["p".into(), "q".into()]).placeholder("pick"))
}

#[test]
fn a_path_through_a_nameless_level_is_none() {
    let (app, _) = start::<Orphan>();
    assert!(app.shows("pick"), "{:?}", app.screen().texts());
    assert!(opened::<Orphan>().is_empty());
}

/// What shows a text beside its own, each given a space for it.
#[component]
fn Beside() -> impl IntoElement {
    let row = |cells: [&'static str; 6]| cells.map(SharedString::from).to_vec();
    view()
        .child(aspect_ratio().ratio(2.0).label(" "))
        .child(barcode().value("ELY01").label(" "))
        .child(blockquote().text("quote").cite(" "))
        .child(caption().text("caption").index(" "))
        .child(checkbox().label("check").error(" "))
        .child(empty_state().title("empty").body(" "))
        .child(heading().text("heading").index(" "))
        .child(kbd().keys(vec!["K".into(), " ".into()]).action(" "))
        .child(label().text("name").note(" ").required(" "))
        .child(number_display().value(1.0).label(" ").unit(" "))
        .child(progress_bar().label("bar").value(4.0).format(" "))
        .child(progress_ring().label("ring").value(4.0).format(" "))
        .child(rating().label("rating").value(2).step("{n} of {total}").format(" "))
        .child(relative_time().label(" "))
        .child(slider().label("slider").value(vec![5.0]).format(" "))
        .child(switch().label("switch").on(" ").off(" "))
        .child(week_view().label("week").start("2026-12-06").now(" ").weekdays(blanks(7)).events(vec![row(["0", "09:00", "12:00", "event", " ", ""])]))
}

#[test]
fn a_space_takes_no_line_beside_another_text() {
    let (app, _) = start::<Beside>();
    let nodes = app.screen().layout_nodes();
    let blank: Vec<String> = nodes.iter().filter(|n| !n.hidden && n.text.as_ref().is_some_and(|t| t.text.text.trim().is_empty())).map(|n| {
        let near = nodes.iter().skip_while(|o| o.id != n.id).find_map(|o| o.text.as_ref().map(|t| t.text.text.to_string()).filter(|t| !t.trim().is_empty()));
        format!("before {near:?}: {:?}", n.bounds)
    }).collect();
    assert!(blank.is_empty(), "{}", blank.join("\n"));
    assert!(app.screen().matches("role:image[ELY01]").unwrap(), "a code without a name goes by its value");
}
