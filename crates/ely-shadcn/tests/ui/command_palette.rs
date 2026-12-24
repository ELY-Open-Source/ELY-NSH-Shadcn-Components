//! 0171 CommandPalette: typing narrows the commands; Return runs the highlighted one; groups need no headings; the keystroke opens it.

use ely_nsh_shadcn::{CommandPaletteEvent, CommandPaletteVariant, command_palette};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(command_palette().label("palette").placeholder("find").groups(vec!["routing".into(), "system".into()]).commands(vec![vec!["arm all".into(), "mute bus".into()], vec!["save slot".into()]]).variant(CommandPaletteVariant::Inline).on_run(move |e: &CommandPaletteEvent| {
        let CommandPaletteEvent::Run(a, b) = e;
        got.set((*a * 10 + *b) as i64);
    })).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:find", "save\n").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:10"), "{:?}", app.screen().texts());
}

#[component]
fn ModalProbe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(command_palette().label("palette").trigger("open").placeholder("find").groups(vec!["routing".into()]).commands(vec![vec!["arm all".into()]]).on_run(move |e: &CommandPaletteEvent| {
        let CommandPaletteEvent::Run(a, b) = e;
        got.set((*a * 10 + *b) as i64);
    })).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn tab_and_enter_in_the_open_palette_do_not_close_it() {
    let (mut app, _) = start::<ModalProbe>();
    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();
    app.press("open").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("arm all"), "{:?}", app.screen().texts());
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("enter").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("arm all") || app.shows("got:0"), "{:?}", app.screen().texts());
}

#[test]
fn the_keystroke_opens_it_and_escape_closes_it() {
    let (mut app, _) = start::<ModalProbe>();
    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();
    app.press_key("mod+k").unwrap();
    assert!(app.settle());
    assert!(app.shows("arm all"), "{:?}", app.screen().texts());
    app.press_key("escape").unwrap();
    assert!(app.settle());
    assert!(!app.shows("arm all"), "{:?}", app.screen().texts());
}

#[component]
fn Loose() -> impl IntoElement {
    let got = signal(-1_i64);
    view()
        .child(command_palette().label("palette").placeholder("find").commands(vec![vec!["one".into()], vec!["two".into()]]).shortcuts(vec![vec!["⌘1".into()]]).empty("nothing").variant(CommandPaletteVariant::Inline).on_run(move |e: &CommandPaletteEvent| {
            let CommandPaletteEvent::Run(a, b) = e;
            got.set((*a * 10 + *b) as i64);
        }))
        .child(text(move || format!("got:{}", got.get())))
}

#[test]
fn commands_without_headings_show_and_nothing_found_is_said() {
    let (mut app, _) = start::<Loose>();
    assert!(app.shows("one") && app.shows("two") && app.shows("⌘1") && !app.shows("nothing"), "{:?}", app.screen().texts());
    app.press("label:two").unwrap();
    assert!(app.settle());
    assert!(app.shows("got:10"), "{:?}", app.screen().texts());
    app.type_text("label:find", "zz").unwrap();
    assert!(app.settle());
    assert!(app.shows("nothing") && !app.shows("one"), "{:?}", app.screen().texts());
}

#[component]
fn Unnamed() -> impl IntoElement {
    view().child(command_palette().label("hidden")).child(command_palette().label("palette").commands(vec![vec!["one".into()], vec!["two".into()]]).variant(CommandPaletteVariant::Inline))
}

#[test]
fn a_button_without_a_name_is_not_there_and_a_field_without_a_hint_has_the_name_of_the_palette() {
    let (mut app, _) = start::<Unnamed>();
    assert_eq!(app.screen().count("role:button"), Ok(0));
    app.type_text("label:palette", "zz").unwrap();
    assert!(app.settle());
    assert!(!app.shows("one"), "{:?}", app.screen().texts());
}
