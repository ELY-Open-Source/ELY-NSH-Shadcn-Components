//! A control that takes no press leaves the touches around it to its neighbors: no view heard as disabled grows its touch area.

use ely_nsh_shadcn::{Size, tokens::stroke, *};
use nsh_core::{MountItem, prelude::*};

use crate::start;

/// The controls that grow their touch area and can be disabled, all disabled.
#[component]
fn Off() -> impl IntoElement {
    let names = || vec![SharedString::from("a"), "b".into()];
    view()
        .gap(px(40.0))
        .child(button().label("button").size(Size::Small).disabled(true))
        .child(checkbox().label("checkbox").disabled(true))
        .child(chip_select().label("chips").items(names()).disabled(true))
        .child(hold_button().label("hold").size(Size::Small).disabled(true))
        .child(icon_button().label("icon").size(Size::Small).disabled(true))
        .child(icon_picker().label("glyphs").names(vec!["Search".into()]).search("filter").empty("none").disabled(true))
        .child(input_affix().label("affix").disabled(true))
        .child(link().text("link").disabled(true))
        .child(loading_button().label("loading").loading(true))
        .child(masked_input().label("mask").mask("00").disabled(true))
        .child(multi_select().label("many").value(vec!["a".into()]).words(vec!["c".into(), "o".into(), "n".into(), "e".into()]).disabled(true))
        .child(number_field().label("number").variant(NumberFieldVariant::Unit).units(vec!["kg".into()]).disabled(true))
        .child(password_field().label("secret").words(vec!["show".into()]).disabled(true))
        .child(power_toggle().label("power").size(Size::Small).disabled(true))
        .child(radio_group().label("radio").items(names()).disabled(true))
        .child(rocker_switch().label("rocker").disabled(true))
        .child(scrubbable_number().label("scrub").disabled(true))
        .child(search_field().label("search").value("q").clear("clear").variant(SearchFieldVariant::Ghost).disabled(true))
        .child(split_button().label("split").items(names()).more("more").disabled(true))
        .child(switch().label("switch").disabled(true))
        .child(tag().label("tag").remove("remove").on_remove(|| {}).disabled(true))
        .child(tag_input().label("tags").tags(names()).remove("remove {label}").disabled(true))
        .child(text_field().label("text").invalid(true).disabled(true))
        .child(toggle_button().label("toggle").size(Size::Small).disabled(true))
        .child(toggle_chip().label("chip").size(Size::Small).disabled(true))
        .child(transfer_list().items(names()).words(moves()).disabled(true))
        .child(lightbox().open(true).images(names()).controls(vec!["prev".into(), "next".into(), "close".into()]))
}

/// Words that bring in a transfer list's filter and four buttons.
fn moves() -> TransferListWords {
    let mut words = TransferListWords::default();
    (words.search, words.add, words.add_all) = ("filter list".into(), "move".into(), "move all".into());
    (words.remove, words.remove_all) = ("return".into(), "return all".into());
    words
}

/// A field that is wrong but takes typing: its two states are not mixed up.
#[component]
fn Wrong() -> impl IntoElement {
    view().child(text_field().label("text").invalid(true))
}

/// The names of the views last mounted as disabled, and which of them grow their touch area.
fn disabled(items: &[MountItem]) -> (Vec<String>, Vec<String>) {
    let mut last = std::collections::HashMap::new();
    for item in items {
        if let MountItem::ViewProps { id, props } = item {
            last.insert(*id, props);
        }
    }
    last.retain(|_, props| props.accessibility.state.disabled);
    let grown = last.values().filter(|props| props.hit_slop != nsh_core::EdgeInsets::default());
    let names = last.values().map(|props| props.accessibility.label.as_ref().map(ToString::to_string).unwrap_or_default());
    (names.collect(), grown.map(|props| format!("{:?} {:?}", props.accessibility.label, props.hit_slop)).collect())
}

#[test]
fn no_disabled_view_grows_its_touch_area() {
    let (_app, seen) = start::<Off>();
    let (off, grown) = disabled(&seen.lock().unwrap());
    assert!(off.len() >= 34, "only {} disabled views mounted", off.len());
    for name in ["number kg", "show", "power", "remove", "filter list", "move", "move all", "return", "return all"] {
        assert!(off.iter().any(|label| label == name), "{name} is not mounted: {off:?}");
    }
    assert!(grown.is_empty(), "{grown:#?}");
}

#[test]
fn a_wrong_field_keeps_its_touch_area() {
    let (_app, seen) = start::<Wrong>();
    let seen = seen.lock().unwrap();
    let state = seen.iter().rev().find_map(|item| match item {
        MountItem::ViewProps { props, .. } if props.accessibility.state.invalid => Some((props.accessibility.state.disabled, props.hit_slop.top)),
        _ => None,
    });
    assert_eq!(state, Some((false, stroke::BORDER)), "wrong, not disabled, and grown over its box's border");
}
