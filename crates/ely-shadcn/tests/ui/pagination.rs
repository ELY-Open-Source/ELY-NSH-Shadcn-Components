//! 0112 Pagination: Next and a page cell report the page, Previous stops at the first; screen readers hear each cell by its label.

use ely_nsh_shadcn::pagination;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let page = signal(3_u32);
    view()
        .child(
            pagination()
                .page(page)
                .total(12)
                .label("takes")
                .previous("previous page")
                .next("next page")
                .page_label("page {n}")
                .ellipsis("more pages")
                .on_change(move |p: &u32| page.set(*p)),
        )
        .child(text(move || format!("page:{}", page.get())))
}

#[test]
fn next_and_cells_change_the_page() {
    let (mut app, _) = start::<Probe>();
    app.press("label:next page").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("page:4"), "{:?}", app.screen().texts());
    app.press("label:page 12").unwrap();
    assert!(app.settle());
    assert!(app.shows("page:12"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:more pages").unwrap());
}

#[test]
fn a_phone_keeps_the_cells_on_one_row() {
    let (app, _) = start::<Probe>();
    let nodes = app.screen().layout_nodes();
    let top = |label: &str| nodes.iter().find(|n| n.id == app.screen().id(label).unwrap()).unwrap().bounds.origin.y;
    assert!(app.screen().matches("label:page 1").unwrap() && app.screen().matches("label:page 3").unwrap());
    assert_eq!(top("label:previous page"), top("label:next page"));
}

#[component]
fn Narrow() -> impl IntoElement {
    view().w(px(280.0)).child(pagination().page(3).total(5).label("takes").previous("previous page").next("next page").page_label("page {n}").ellipsis("more pages"))
}

#[test]
fn a_box_too_narrow_for_the_pages_reads_the_page_instead() {
    let (app, _) = start::<Narrow>();
    assert!(app.shows("3 / 5"), "{:?}", app.screen().texts());
    assert!(!app.screen().matches("label:page 3").unwrap());
}
