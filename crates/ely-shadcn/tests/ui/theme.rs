//! Theme switches and the system appearance restyle the tree without creating or removing views; a theme switch keeps the app's light/dark.

use ely_nsh_shadcn::{ButtonVariant, StackVariant, button, stack, theme};
use nsh_core::{
    MountItem,
    element::{Appearance, set_color_scheme},
    platform::ColorScheme,
    prelude::*,
};

use crate::{Seen, start};

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(button().label("to-cobalt").on_press(|| theme::apply("cobalt").unwrap()))
        .child(button().label("to-dark").on_press(|| set_color_scheme(Appearance::Dark)))
        .child(text(|| if dark() { "scheme dark" } else { "scheme light" }))
        .child(stack().variant(StackVariant::Row).child(button().label("primary").variant(ButtonVariant::Primary)).child(button().label("outline")))
}

fn structural(seen: &Seen) -> Vec<MountItem> {
    let items = seen.lock().unwrap();
    items.iter().filter(|i| matches!(i, MountItem::Create { .. } | MountItem::Remove { .. } | MountItem::Delete { .. })).cloned().collect()
}

fn styles(seen: &Seen) -> usize {
    seen.lock().unwrap().iter().filter(|i| matches!(i, MountItem::ViewStyle { .. })).count()
}

#[test]
fn theme_switch_restyles_without_rebuilding() {
    let (mut app, seen) = start::<Probe>();
    seen.lock().unwrap().clear();
    app.press("TO-COBALT").unwrap();
    assert!(app.settle(), "the app never settled");
    let structural = structural(&seen);
    assert!(structural.is_empty(), "a theme switch created or removed views: {structural:?}");
    assert!(styles(&seen) > 0, "a theme switch restyles nothing");
}

#[test]
fn system_dark_mode_rebuilds_nothing() {
    let (mut app, seen) = start::<Probe>();
    seen.lock().unwrap().clear();
    app.set_environment("dark", |e| e.color_scheme = ColorScheme::Dark).unwrap();
    assert!(app.settle(), "the app never settled");
    let structural = structural(&seen);
    assert!(structural.is_empty(), "dark mode created or removed views: {structural:?}");
}

#[test]
fn themes_are_listed_and_unknown_ones_fail() {
    let list = ely_nsh_shadcn::Themes::list();
    assert_eq!(list.len(), 10);
    assert_eq!(list[0].id.as_ref(), "orthographic");
    assert!(theme::apply("nope").unwrap_err().contains("unknown theme"));
}

#[test]
fn a_theme_switch_keeps_the_apps_light_or_dark() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:scheme light").unwrap(), "on screen: {:?}", app.screen().texts());
    app.press("TO-DARK").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("TO-COBALT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:scheme dark").unwrap(), "a theme switch dropped the app's dark: {:?}", app.screen().texts());
}
