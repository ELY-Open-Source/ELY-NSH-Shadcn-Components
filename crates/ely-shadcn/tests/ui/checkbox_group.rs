//! 0042 CheckboxGroup: presses check and clear options; the chosen labels come in the items' order, in both variants.

use ely_nsh_shadcn::{CheckboxGroupVariant, checkbox_group};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let (list, cards) = (signal(String::from("none")), signal(String::from("none")));
    view()
        .child(checkbox_group().label("channels").items(vec!["volt".into(), "amp".into(), "temp".into()]).on_change(move |v: &Vec<String>| list.set(v.join(","))))
        .child(
            checkbox_group()
                .label("modules")
                .items(vec!["hpf".into(), "limiter".into()])
                .meta(vec!["80 hz".into(), "-0.3 dbfs".into()])
                .variant(CheckboxGroupVariant::Card)
                .on_change(move |v: &Vec<String>| cards.set(v.join(","))),
        )
        .child(text(move || format!("list:{} cards:{}", list.get(), cards.get())))
}

#[test]
fn presses_check_options_in_order() {
    let (mut app, _) = start::<Probe>();
    app.press("label:temp").unwrap();
    app.press("label:volt").unwrap();
    app.press("label:limiter").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("list:volt,temp cards:limiter"), "{:?}", app.screen().texts());
    app.press("label:volt").unwrap();
    assert!(app.settle());
    assert!(app.shows("list:temp cards:limiter"));
}
