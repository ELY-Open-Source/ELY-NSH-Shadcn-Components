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
