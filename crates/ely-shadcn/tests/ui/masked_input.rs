//! 0022 MaskedInput: digits go into the pattern's places with its fixed characters between them; the pattern's own digits are never read as typed.

use ely_nsh_shadcn::masked_input;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let (digits, done) = (signal(String::new()), signal(String::new()));
    let field = move |label: &'static str, mask: &'static str| masked_input().label(label).mask(mask).on_change(move |d: &String| digits.set(d.clone())).on_complete(move |d: &String| done.set(d.clone()));
    view()
        .child(field("date", "####-##-##"))
        .child(field("phone", "+1 (###) ###-####"))
        .child(field("share", "(##)"))
        .child(text(move || format!("digits:{} done:{}", digits.get(), done.get())))
}

#[test]
fn digits_fill_the_pattern_and_complete_it() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:date", "20261209").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("digits:20261209 done:2026-12-09"));
    assert_eq!(app.screen().input_text("label:date").unwrap(), Some("2026-12-09"));
}

#[test]
fn a_digit_of_the_pattern_is_not_a_typed_one() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:phone", "5550148920").unwrap();
    assert!(app.settle());
    assert!(app.shows("digits:5550148920 done:+1 (555) 014-8920"), "{:?}", app.screen().texts());
    app.type_text("label:share", "42").unwrap();
    assert!(app.settle());
    assert!(app.shows("digits:42 done:(42)"), "a pattern's end is missing: {:?}", app.screen().texts());
}

#[component]
fn Fixed() -> impl IntoElement {
    let done = signal(0);
    view().child(masked_input().label("fixed").mask("--").on_complete(move |_: &String| done.update(|n| *n += 1))).child(text(move || format!("done:{}", done.get())))
}

#[test]
fn a_pattern_without_places_is_never_complete() {
    let (mut app, _) = start::<Fixed>();
    app.type_text("label:fixed", "12").unwrap();
    assert!(app.settle());
    assert!(app.shows("done:0"), "{:?}", app.screen().texts());
}

#[test]
fn a_full_pattern_takes_no_more_digits() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:date", "202612095").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().input_text("label:date").unwrap(), Some("2026-12-09"));
}

#[component]
fn Counted() -> impl IntoElement {
    let (changes, done) = (signal(0), signal(0));
    view()
        .child(masked_input().label("share").mask("(##)").on_change(move |_: &String| changes.update(|n| *n += 1)).on_complete(move |_: &String| done.update(|n| *n += 1)))
        .child(text(move || format!("changes:{} done:{}", changes.get(), done.get())))
}

#[test]
fn an_edit_that_changes_no_digit_is_undone_and_not_reported() {
    let (mut app, _) = start::<Counted>();
    app.type_text("label:share", "42").unwrap();
    assert!(app.settle());
    let shown = app.screen().input_text("label:share").unwrap().map(str::to_owned);
    assert!(app.shows("changes:2 done:1"), "{:?}", app.screen().texts());
    app.type_text("label:share", "7").unwrap();
    assert!(app.settle());
    assert!(app.shows("changes:2 done:1"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().input_text("label:share").unwrap().map(str::to_owned), shown);
}
