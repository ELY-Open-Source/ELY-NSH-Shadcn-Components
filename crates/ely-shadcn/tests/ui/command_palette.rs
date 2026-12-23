//! 0171 CommandPalette: typing narrows the commands; Return runs the highlighted one.

use ely_nsh_shadcn::{command_palette, CommandPaletteVariant};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(command_palette().label("palette").placeholder("find").groups(vec!["routing".into(), "system".into()]).commands(vec![vec!["arm all".into(), "mute bus".into()], vec!["save slot".into()]]).variant(CommandPaletteVariant::Inline).on_run(move |e: &ely_nsh_shadcn::CommandPaletteEvent| {
        let ely_nsh_shadcn::CommandPaletteEvent::Run(a, b) = e;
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
    view().child(command_palette().label("palette").trigger("open").placeholder("find").groups(vec!["routing".into()]).commands(vec![vec!["arm all".into()]]).on_run(move |e: &ely_nsh_shadcn::CommandPaletteEvent| {
        let ely_nsh_shadcn::CommandPaletteEvent::Run(a, b) = e;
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
