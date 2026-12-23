//! 0034 ChipSelect: presses latch and release chips; the chosen labels come in the items' order.

use ely_nsh_shadcn::chip_select;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(String::from("none"));
    view()
        .child(chip_select().label("types").items(vec!["osc".into(), "env".into(), "lfo".into()]).on_change(move |v: &Vec<String>| value.set(v.join(","))))
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn presses_latch_and_release_chips() {
    let (mut app, _) = start::<Probe>();
    app.press("label:lfo").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:osc").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:osc,lfo"), "{:?}", app.screen().texts());
    app.press("label:osc").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:lfo"));
}
