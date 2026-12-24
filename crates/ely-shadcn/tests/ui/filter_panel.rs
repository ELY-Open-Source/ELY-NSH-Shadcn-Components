//! 0133 FilterPanel: chips report the chosen options of every group; apply reports them, reset clears them; an option that goes is no longer chosen.

use ely_nsh_shadcn::filter_panel;
use nsh_core::prelude::*;

use crate::{blanks, start};

#[component]
fn Probe() -> impl IntoElement {
    let (said, options) = (signal(String::new()), signal(vec![SharedString::from("48 kHz / 96 kHz"), "analog / midi".into()]));
    view()
        .child(
            filter_panel()
                .title("filter")
                .groups(vec!["rate".into(), "bus".into()])
                .options(options)
                .apply("show {n}")
                .reset("reset")
                .results(7)
                .on_change(move |v: &Vec<String>| said.set(format!("change {}", v.join(","))))
                .on_apply(move |v: &Vec<String>| said.set(format!("apply {}", v.join(","))))
                .on_reset(move || said.set("reset".into())),
        )
        .child(text("fewer").focusable(false).on_press(move || options.set(vec!["48 kHz".into(), "analog / midi".into()])).p(px(16.0)))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn chooses_applies_and_resets() {
    let (mut app, _) = start::<Probe>();
    app.press("label:96 kHz").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:midi").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 96 kHz,midi") && app.shows("2"), "{:?}", app.screen().texts());
    app.press("show 7").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:apply 96 kHz,midi"), "{:?}", app.screen().texts());
    app.press("reset").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:reset") && !app.shows("2"), "{:?}", app.screen().texts());
}

#[test]
fn an_option_that_goes_is_no_longer_chosen() {
    let (mut app, _) = start::<Probe>();
    app.press("label:96 kHz").unwrap();
    app.press("label:analog").unwrap();
    app.press("text:fewer").unwrap();
    assert!(app.settle());
    app.press("show 7").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:apply analog") && app.shows("1"), "{:?}", app.screen().texts());
}

#[component]
fn Narrow() -> impl IntoElement {
    view().w(px(272.0)).child(filter_panel().title("filter").apply("show {n} deployments").reset("reset").results(240))
}

#[test]
fn a_label_too_long_to_stand_beside_reset_keeps_in_its_button() {
    let (app, _) = start::<Narrow>();
    let at = |selector: &str| app.screen().layout(selector).unwrap().unwrap().bounds;
    let (reset, apply, words) = (at("role:button[reset]"), at("role:button[show 240 deployments]"), at("text:show 240 deployments"));
    assert!(words.origin.x >= apply.origin.x && words.origin.x + words.size.width <= apply.origin.x + apply.size.width, "{words:?} {apply:?}");
    assert!(reset.origin.y + reset.size.height <= apply.origin.y && reset.size.width == apply.size.width, "{reset:?} {apply:?}");
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(filter_panel().title("filter").groups(vec!["bus".into()]))
}

#[test]
fn without_labels_there_are_no_buttons() {
    let (app, _) = start::<Bare>();
    assert_eq!((app.screen().count("role:button").unwrap(), blanks(&app)), (0, 0), "{:?}", app.screen().texts());
}
