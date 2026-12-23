//! 0359 PageIndicatorLeds: the buttons step pages and the row reports the page.

use ely_nsh_shadcn::page_indicator_leds;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            page_indicator_leds()
                .label("pages")
                .total(12)
                .labels(vec!["Page {n} of {total}".into(), "Previous page".into(), "Next page".into()])
                .on_change(move |p: &u32| said.set(format!("page {p}"))),
        )
}

#[test]
fn buttons_step_pages() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.screen().matches("label:Page 1 of 12").unwrap());
    app.press("label:Next page").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:page 1"), "{:?}", app.screen().texts());
    app.press("label:Previous page").unwrap();
    assert!(app.shows("said:page 0"), "{:?}", app.screen().texts());
}
