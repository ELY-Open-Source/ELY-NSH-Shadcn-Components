//! 0015 PasswordField: hidden until the eye is pressed; a new password has a meter that names its strength (the scores: the unit test in the crate).

use ely_nsh_shadcn::{PasswordFieldVariant, password_field};
use nsh_core::prelude::*;

use crate::start;

fn words() -> Vec<SharedString> {
    ["show secret", "weak", "fair", "good", "strong"].map(SharedString::from).to_vec()
}

#[component]
fn Probe() -> impl IntoElement {
    let sent = signal(String::new());
    view()
        .child(password_field().label("secret").words(words()).variant(PasswordFieldVariant::New).on_submit(move |p: &String| sent.set(p.clone())))
        .child(text(move || format!("sent:{}", sent.get())))
}

#[test]
fn the_eye_reveals_and_a_new_password_has_its_meter() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.shows("weak"), "an empty field has a strength: {:?}", app.screen().texts());
    app.type_text("label:secret >> nth=0", "ab").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("weak"), "{:?}", app.screen().texts());
    app.type_text("label:secret >> nth=0", "Deploy-04\n").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().count("role:progressbar").unwrap(), 1);
    assert!(app.shows("strong") && app.shows("sent:abDeploy-04"), "{:?}", app.screen().texts());
    app.press("label:show secret").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().accessibility_state("label:show secret").unwrap().pressed, Some(nsh_core::Checked::True));
}

#[component]
fn Login() -> impl IntoElement {
    view().child(password_field().label("secret").words(words()).hint("wrong password").invalid(true))
}

#[test]
fn a_saved_password_has_no_meter_and_shows_its_error() {
    let (app, _) = start::<Login>();
    assert_eq!(app.screen().count("role:progressbar").unwrap(), 0);
    assert!(app.shows("wrong password") && !app.shows("strong"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().count("label:show secret").unwrap(), 1);
}

#[component]
fn Wordless() -> impl IntoElement {
    view().child(password_field().label("secret").words(vec!["show secret".into()]).value("Deploy-04x").variant(PasswordFieldVariant::New))
}

#[test]
fn a_meter_without_words_is_its_segments_across_the_whole_width() {
    let (app, _) = start::<Wordless>();
    let nodes = app.screen().layout_nodes();
    let meter = nodes.iter().find(|n| n.id == app.screen().id("role:progressbar").unwrap()).unwrap();
    let row = nodes.iter().find(|n| n.parent == meter.id).unwrap();
    assert_eq!(row.bounds.size.width, meter.bounds.size.width, "the segments leave room for words there are none of");
    assert!(app.screen().accessibility(Some("role:progressbar")).unwrap().unwrap().value.is_none_or(|v| !v.is_empty()));
}

#[component]
fn Nameless() -> impl IntoElement {
    view().child(password_field().label("secret").words(vec![]).value("abc"))
}

#[test]
fn without_a_name_there_is_no_eye() {
    let (app, seen) = start::<Nameless>();
    let presses = seen.lock().unwrap().iter().filter(|i| matches!(i, nsh_core::MountItem::Events { events, .. } if events.contains(nsh_core::EventKind::Press))).count();
    assert_eq!(presses, 0, "{:?}", app.screen().texts());
}

#[component]
fn Muted() -> impl IntoElement {
    let named = signal(true);
    view()
        .child(password_field().label("secret").value("Deploy-04x").words(Prop::bind(move || if named.get() { words() } else { vec![" ".into()] })))
        .child(nsh_base::button().accessibility_label(Some(SharedString::from("mute"))).on_press(move || named.update(|n| *n = !*n)).size(px(48.0)))
}

#[test]
fn a_shown_password_is_hidden_again_once_its_eye_is_gone() {
    let (mut app, seen) = start::<Muted>();
    let secure = || seen.lock().unwrap().iter().rev().find_map(|item| match item {
        nsh_core::MountItem::Input { config, .. } => Some(config.secure),
        _ => None,
    });
    app.press("label:show secret").unwrap();
    assert!(app.settle());
    assert_eq!(secure(), Some(false));
    app.press("label:mute").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().count("label:show secret").unwrap(), 0);
    assert_eq!(secure(), Some(true), "the password stays readable without a way to hide it");
    app.press("label:mute").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().count("label:show secret").unwrap(), 1);
    assert_eq!(secure(), Some(true), "the password shows again by itself");
}
