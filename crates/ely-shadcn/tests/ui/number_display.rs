//! 0070 NumberDisplay: screen readers hear the formatted number; a new value reaches the label; a change has a sign and an arrow, unless it rounds to nothing; a number too wide for its column shrinks after its unit gave way.

use ely_nsh_shadcn::{NumberDisplayVariant, number_display};
use nsh_core::{MountItem, NodeId, TransformKind, ViewKind, prelude::*};
use nsh_testing::Headless;

use crate::{Seen, frame_of, parent_of, start};

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(-3.5);
    view()
        .child(number_display().value(value).decimals(1).label("bus").unit("dbfs").variant(NumberDisplayVariant::Delta))
        .child(ely_nsh_shadcn::button().label("raise").on_press(move || value.set(12.0)))
        .child(ely_nsh_shadcn::button().label("level").on_press(move || value.set(-0.04)))
}

#[test]
fn the_label_follows_the_value() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:bus -3.5 dbfs").unwrap(), "{:?}", app.screen().texts());
    app.press("raise").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:bus +12.0 dbfs").unwrap(), "{:?}", app.screen().texts());
}

#[test]
fn a_change_shows_its_sign_and_arrow_unless_it_rounds_to_nothing() {
    let (mut app, _) = start::<Probe>();
    let arrows = |app: &nsh_testing::Headless| app.screen().layout_nodes().iter().filter(|n| n.kind == ViewKind::Canvas).count();
    assert!(app.shows("−") && arrows(&app) == 1, "{:?}", app.screen().texts());
    app.press("raise").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("+") && arrows(&app) == 1, "{:?}", app.screen().texts());
    app.press("level").unwrap();
    assert!(app.settle());
    assert!(app.screen().matches("label:bus 0.0 dbfs").unwrap(), "{:?}", app.screen().texts());
    assert!(!app.shows("+") && !app.shows("−") && arrows(&app) == 0, "{:?}", app.screen().texts());
}

#[component]
fn Edges() -> impl IntoElement {
    view()
        .child(number_display().label("unset"))
        .child(number_display().label("lost").value(f64::NAN).unit("ms"))
        .child(number_display().label("fine").value(0.1 + 0.2).decimals(2))
        .child(number_display().value(7.0))
}

#[test]
fn values_read_as_they_are_formatted() {
    let (app, _) = start::<Edges>();
    for label in ["unset 0", "lost – ms", "fine 0.30", "7"] {
        assert!(app.screen().matches(&format!("label:{label}")).unwrap(), "{label}: {:?}", app.screen().texts());
    }
}

#[component]
fn Deep() -> impl IntoElement {
    view().child(number_display().label("third").value(1.0 / 3.0).decimals(u32::MAX))
}

#[test]
fn it_shows_no_more_digits_than_a_number_holds() {
    let (app, _) = start::<Deep>();
    assert!(app.screen().matches("label:third 0.333333333333333").unwrap(), "{:?}", app.screen().texts());
}

/// The left and right edges the digits and signs on screen are drawn at, the scales of the views around them applied.
pub(crate) fn drawn(app: &Headless, seen: &Seen) -> Vec<(f32, f32)> {
    let items = seen.lock().unwrap();
    let scaled = |id: NodeId, width: f32, x: f32| {
        let style = items.iter().rev().find_map(|item| match item {
            MountItem::ViewStyle { id: of, style } if *of == id => Some(style),
            _ => None,
        });
        style.map_or(x, |style| {
            let about = style.transform_origin.x.to_points(px(width).into(), px(16.0)).0;
            let scales = style.transform.ops().iter().filter(|op| matches!(op.kind, TransformKind::Scale | TransformKind::ScaleX));
            scales.fold(x, |x, op| about + (x - about) * op.value)
        })
    };
    let edge = |id: NodeId, mut x: f32| {
        let mut at = Some(id);
        while let Some((id, frame)) = at.and_then(|id| Some((id, frame_of(&items, id)?))) {
            x = scaled(id, frame.size.width.0, x) + frame.origin.x.0;
            at = parent_of(&items, id);
        }
        x
    };
    let marks = app.screen().layout_nodes().into_iter().filter(|n| n.text.as_ref().is_some_and(|t| t.text.text.starts_with("0\n1") || t.text.text.trim() == "+"));
    marks.map(|n| (edge(n.id, 0.0), edge(n.id, n.bounds.size.width.0))).collect()
}

/// A column whose width the test changes, and a unit it spells out.
#[component]
fn Column() -> impl IntoElement {
    let (room, unit) = (signal(280.0_f32), signal(SharedString::from("s")));
    view()
        .child(view().w(move || px(room.get())).items_start().child(number_display().label("requests").value(12_345_678.0).unit(unit).size(ely_nsh_shadcn::Size::Large)))
        .child(ely_nsh_shadcn::button().label("spell out").on_press(move || unit.set("requests per second".into())))
        .child(ely_nsh_shadcn::button().label("squeeze").on_press(move || room.set(120.0)))
        .child(ely_nsh_shadcn::button().label("widen").on_press(move || room.set(280.0)))
}

#[test]
fn a_number_keeps_to_its_column_and_grows_back_with_it() {
    let (mut app, seen) = start::<Column>();
    let whole = drawn(&app, &seen);
    assert_eq!(whole.len(), 8, "{whole:?}");
    app.press("spell out").unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(drawn(&app, &seen), whole, "a long unit moves the digits");
    let reach = app.screen().layout("text:requests per second").unwrap().unwrap().bounds;
    assert!((reach.origin.x + reach.size.width).0 <= 280.5, "{reach:?}");
    app.press("squeeze").unwrap();
    assert!(app.settle());
    let squeezed = drawn(&app, &seen);
    assert!(squeezed.iter().all(|(left, right)| *left >= 0.0 && *right <= 120.5 && right > left), "{squeezed:?}");
    app.press("widen").unwrap();
    assert!(app.settle());
    assert_eq!(drawn(&app, &seen), whole);
}
