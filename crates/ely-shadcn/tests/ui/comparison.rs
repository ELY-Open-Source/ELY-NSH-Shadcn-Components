//! 0158 Comparison: cells line up under products, the recommended one is tagged, a product press reports.

use ely_nsh_shadcn::comparison;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let picked = signal(None::<u32>);
    view()
        .child(
            comparison()
                .label("plans")
                .products(vec!["solo".into(), "rack".into()])
                .features(vec!["inputs".into()])
                .values(vec![vec!["2".into(), "16".into()]])
                .recommended("best")
                .pick(1)
                .on_select(move |i: &u32| picked.set(Some(*i))),
        )
        .child(text(move || format!("picked:{:?}", picked.get())))
}

#[test]
fn a_product_press_reports() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("16") && app.shows("BEST"), "{:?}", app.screen().texts());
    app.press("label:rack best").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("picked:Some(1)"), "{:?}", app.screen().texts());
}
