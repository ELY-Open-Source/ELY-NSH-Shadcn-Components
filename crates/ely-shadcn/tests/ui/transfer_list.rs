//! 0038 TransferList: checked rows move across with their button, all with the other; a button with nothing to move takes no press; the filter bounds what moves.

use ely_nsh_shadcn::{TransferListWords, transfer_list};
use nsh_core::prelude::*;

use crate::start;

fn words() -> TransferListWords {
    let mut w = TransferListWords::default();
    (w.source, w.target, w.add, w.remove, w.add_all, w.remove_all) = ("in".into(), "out".into(), "add".into(), "remove".into(), "add all".into(), "remove all".into());
    (w.search, w.count, w.empty) = ("filter".into(), "{n}/{total}".into(), "none".into());
    w
}

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(String::from("nothing"));
    view()
        .child(transfer_list().items(vec!["mic".into(), "line".into(), "aux".into()]).words(words()).on_change(move |v: &Vec<String>| value.set(v.join(","))))
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn checked_rows_move_across() {
    let (mut app, _) = start::<Probe>();
    assert!(app.press("label:add").is_err(), "nothing is checked, and the button takes a press");
    app.press("label:aux").unwrap();
    app.press("label:mic").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("2/3"), "{:?}", app.screen().texts());
    app.press("label:add").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:mic,aux") && app.shows("0/1") && app.shows("0/2"), "{:?}", app.screen().texts());
    app.press("label:remove all").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:") && app.shows("none"), "{:?}", app.screen().texts());
}

#[test]
fn all_moves_what_the_filter_shows() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:filter", "i").unwrap();
    assert!(app.settle());
    app.press("label:add all").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:mic,line"), "{:?}", app.screen().texts());
}

#[component]
fn Nameless() -> impl IntoElement {
    view().child(transfer_list().items(vec!["mic".into()]))
}

#[test]
fn without_names_there_are_no_buttons_and_no_filter() {
    let (app, _) = start::<Nameless>();
    assert_eq!(app.screen().count("role:button").unwrap(), 0, "{:?}", app.screen().texts());
    assert!(app.screen().layout_nodes().iter().all(|n| n.kind != nsh_core::ViewKind::Input), "a filter without a name");
}

#[component]
fn Off() -> impl IntoElement {
    view().child(transfer_list().items(vec!["mic".into()]).words(words()).disabled(true))
}

#[test]
fn a_disabled_list_fades_its_buttons_once() {
    let (app, _) = start::<Off>();
    let shown = app.screen().view_style("label:add all").unwrap().unwrap().effective_opacity;
    assert_eq!(shown, ely_nsh_shadcn::tokens::opacity::DISABLED);
}

#[test]
fn a_box_to_check_is_rounded_as_a_checkbox() {
    let (app, _) = start::<Probe>();
    let side = ely_nsh_shadcn::tokens::size::ICON_SMALL;
    let boxes = app.screen().layout_nodes().into_iter().filter(|n| n.bounds.size == nsh_core::Size::new(side, side)).filter_map(|n| app.screen().view_style(&format!("view:{}", n.id)).ok().flatten()).filter(|s| s.border_widths[0] > px(0.0)).map(|s| s.corner_radii[0]).collect::<Vec<_>>();
    assert_eq!(boxes, [ely_nsh_shadcn::tokens::radius::CHECK; 3]);
}

#[component]
fn Muted() -> impl IntoElement {
    let named = signal(true);
    let words = move || {
        let mut w = words();
        if !named.get() {
            w.search = SharedString::default();
        }
        w
    };
    view()
        .child(transfer_list().items(vec!["mic".into(), "aux".into()]).words(Prop::bind(words)))
        .child(nsh_base::button().accessibility_label(Some(SharedString::from("mute"))).on_press(move || named.update(|n| *n = !*n)).size(px(48.0)))
}

#[test]
fn a_filter_that_is_gone_hides_no_rows() {
    let (mut app, _) = start::<Muted>();
    app.type_text("label:filter", "mi").unwrap();
    assert!(app.settle());
    assert!(!app.shows("aux"));
    app.press("label:mute").unwrap();
    assert!(app.settle());
    assert!(app.shows("aux"), "{:?}", app.screen().texts());
    app.press("label:mute").unwrap();
    assert!(app.settle());
    assert!(app.shows("aux"), "an old filter came back: {:?}", app.screen().texts());
}
