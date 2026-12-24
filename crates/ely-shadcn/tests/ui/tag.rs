//! 0074 Tag: the remove button reports once, after the tag faded, and is there only for an app that listens; a disabled tag stays; another name in its place shows again and is not removed for the one before.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::tag;
use nsh_core::{prelude::*, time::Clock};

use crate::{COLUMN, shared_touches, slop, start, start_on, touch_target};

#[component]
fn Probe() -> impl IntoElement {
    let removed = signal(0);
    view()
        .p(px(40.0))
        .child(tag().label("xlr").remove("remove {label}").on_remove(move || removed.update(|n| *n += 1)))
        .child(tag().label("fixed").remove("remove {label}").disabled(true).on_remove(move || removed.update(|n| *n += 1)))
        .child(tag().label("plain"))
        .child(tag().label("unheard").remove("remove {label}"))
        .child(text(move || format!("removed:{}", removed.get())))
}

#[test]
fn remove_key_reports() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("xlr"), "{:?}", app.screen().texts());
    app.press("label:remove xlr").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("removed:1"), "{:?}", app.screen().texts());
}

#[test]
fn a_second_press_while_it_goes_reports_nothing_more() {
    let (mut app, _) = start::<Probe>();
    app.press("label:remove xlr").unwrap();
    app.press("label:remove xlr").unwrap();
    app.wait(Duration::from_millis(400)).unwrap();
    assert!(app.shows("removed:1"), "{:?}", app.screen().texts());
}

#[test]
fn only_a_tag_that_can_go_has_a_button() {
    let (app, seen) = start::<Probe>();
    assert!(!app.screen().enabled("label:remove fixed").unwrap());
    assert!(!app.screen().matches("label:remove unheard").unwrap(), "nobody would hear that it is gone");
    assert_eq!(app.screen().count("role:button"), Ok(2));
    let target = touch_target(&app, &seen, "label:remove xlr");
    assert!(target.width.0 >= 44.0 && target.height.0 >= 44.0, "{target:?}");
}

#[component]
fn Reused() -> impl IntoElement {
    let name = signal(SharedString::from("first"));
    let count = signal(0);
    view()
        .p(px(40.0))
        .child(tag().label(name).remove("remove {label}").on_remove(move || {
            count.update(|n| *n += 1);
            name.set("second".into());
        }))
        .child(text(move || format!("removed:{}", count.get())))
}

#[test]
fn another_name_in_its_place_can_be_removed_too() {
    let (mut app, _) = start::<Reused>();
    app.press("label:remove first").unwrap();
    app.wait(Duration::from_millis(400)).unwrap();
    app.press("label:remove second").unwrap();
    app.wait(Duration::from_millis(400)).unwrap();
    assert!(app.shows("removed:2"), "{:?}", app.screen().texts());
}

#[component]
fn Swapped() -> impl IntoElement {
    let name = signal(SharedString::from("first"));
    let count = signal(0);
    view()
        .p(px(40.0))
        .child(tag().label(name).remove("remove {label}").on_remove(move || count.update(|n| *n += 1)))
        .child(ely_nsh_shadcn::button().label("swap").on_press(move || name.set("second".into())))
        .child(text(move || format!("removed:{}", count.get())))
}

#[test]
fn a_name_that_comes_while_the_one_before_goes_is_not_removed_for_it() {
    let (mut app, _) = start_on::<Swapped>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    app.press("label:remove first").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    app.press("swap").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("second") && app.shows("removed:0"), "{:?}", app.screen().texts());
    app.press("label:remove second").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("removed:1"), "{:?}", app.screen().texts());
}

#[component]
fn Wrapped() -> impl IntoElement {
    let tags = ROWS.iter().map(|name| tag().label(*name).remove("remove {label}").on_remove(|| {})).collect::<Vec<_>>();
    view().p(px(40.0)).child(view().flex_row().flex_wrap().items_center().w(px(200.0)).children(tags))
}

/// The names of tags that wrap onto several rows.
const ROWS: [&str; 6] = ["production", "edge", "api", "marketing", "docs", "ui"];

#[test]
fn the_touch_targets_of_wrapped_tags_do_not_overlap() {
    let (app, seen) = start::<Wrapped>();
    let areas = areas(&app, &seen, &ROWS);
    assert!(areas.iter().any(|a| a.origin.y > areas[0].origin.y), "the tags stand on one row: {areas:?}");
    apart(&areas);
}

/// What a touch on the remove button of each tag in `names` reaches.
fn areas(app: &nsh_testing::Headless, seen: &crate::Seen, names: &[&str]) -> Vec<Bounds<Points>> {
    let area = |name: &&str| {
        let label = format!("label:remove {name}");
        let (bounds, slop) = (app.screen().layout(&label).unwrap().unwrap().bounds, slop(app, seen, &label));
        Bounds::new(
            point(bounds.origin.x - slop.left, bounds.origin.y - slop.top),
            nsh_core::Size::new(bounds.size.width + slop.left + slop.right, bounds.size.height + slop.top + slop.bottom),
        )
    };
    names.iter().map(area).collect()
}

/// Fails where two of `areas` overlap.
fn apart(areas: &[Bounds<Points>]) {
    for (i, a) in areas.iter().enumerate() {
        for b in &areas[i + 1..] {
            let common = a.intersect(b).size;
            assert!(common.width.0 <= 0.01 || common.height.0 <= 0.01, "{a:?} and {b:?} overlap");
        }
    }
}

/// Letters in each size, as names of tags.
const LETTERS: [[&str; 3]; 3] = [["A", "B", "i"], ["C", "D", "j"], ["E", "F", "l"]];

#[component]
fn Letters() -> impl IntoElement {
    let sizes = [ely_nsh_shadcn::Size::Small, ely_nsh_shadcn::Size::Default, ely_nsh_shadcn::Size::Large];
    let row = |(names, size): ([&'static str; 3], ely_nsh_shadcn::Size)| view().flex_row().children(names.map(|name| tag().label(name).size(size).remove("remove {label}").on_remove(|| {})));
    view().p(px(40.0)).children(LETTERS.into_iter().zip(sizes).map(row))
}

#[test]
fn the_touch_targets_of_one_letter_tags_side_by_side_do_not_overlap() {
    let (app, seen) = start::<Letters>();
    apart(&areas(&app, &seen, LETTERS.as_flattened()));
}

/// A name as wide as a [`COLUMN`] beside two of a letter, which give way with it.
const UNEVEN: [&str; 3] = ["a b c d e f g h i j k l m n o p", "q", "r"];

#[component]
fn Squeezed() -> impl IntoElement {
    let sizes = [ely_nsh_shadcn::Size::Small, ely_nsh_shadcn::Size::Default, ely_nsh_shadcn::Size::Large];
    let row = |size| view().w(COLUMN).flex_row().children(UNEVEN.map(|name| tag().label(name).size(size).remove("remove {label}").on_remove(|| {})));
    view().p(px(40.0)).children(sizes.map(row))
}

#[test]
fn the_touch_targets_of_tags_squeezed_into_a_row_do_not_overlap() {
    let (_, seen) = start::<Squeezed>();
    let shared = shared_touches(&seen.lock().unwrap());
    assert!(shared.is_empty(), "{shared:?}");
}
