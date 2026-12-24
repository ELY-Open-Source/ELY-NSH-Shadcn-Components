//! 0170 DropdownMenu: the button opens the choices, the one made is checked; choosing another reports it and names it on the button.

use ely_nsh_shadcn::{DropdownMenuVariant, button, dropdown_menu};
use nsh_core::{Checked, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(dropdown_menu().label("clock").trigger("source").items(vec!["internal".into(), "adat".into()]).on_change(move |i: &u32| got.set(*i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.press("label:source internal").unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(app.screen().accessibility_state("label:internal").unwrap().checked, Some(Checked::True));
    assert_eq!(app.screen().accessibility_state("label:adat").unwrap().checked, Some(Checked::False));
    app.press("label:adat").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:1"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:source adat").unwrap());
}

#[component]
fn Changing() -> impl IntoElement {
    let items = signal(vec![SharedString::from("a"), SharedString::from("b"), SharedString::from("c")]);
    view()
        .child(dropdown_menu().label("letters").trigger("letter").items(items).value(2).variant(DropdownMenuVariant::Ghost))
        .child(button().label("shorten").on_press(move || items.set(vec!["a".into()])))
}

#[test]
fn a_choice_that_is_gone_leaves_the_name_of_the_setting() {
    let (mut app, _) = start::<Changing>();
    assert!(app.shows("c") && !app.shows("letter"), "{:?}", app.screen().texts());
    app.press("shorten").unwrap();
    assert!(app.settle());
    assert!(app.shows("letter") && app.screen().matches("label:letter").unwrap(), "{:?}", app.screen().texts());
}

#[component]
fn Nameless() -> impl IntoElement {
    dropdown_menu().label("letters").items(vec!["a".into()]).value(7)
}

#[test]
fn without_a_setting_or_a_choice_the_button_has_the_name_of_the_menu() {
    let (app, _) = start::<Nameless>();
    assert!(app.screen().matches("role:button[letters]").unwrap());
}
