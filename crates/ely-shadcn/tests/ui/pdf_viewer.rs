//! 0252 PdfViewer: the keys page and the counter follows; zoom steps a quarter; no pages shows the loading plate.

use ely_nsh_shadcn::{PdfViewerVariant, pdf_viewer};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(',').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let labels = names("page {n} of {total},back,on,bigger,smaller,fit,loading,broken,cannot read,pages");
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(pdf_viewer().label("none").labels(labels.clone()))
        .child(pdf_viewer().label("doc").pages(names("p1.png,p2.png,p3.png")).labels(labels).variant(PdfViewerVariant::Single).on_page(move |p: &u32| said.set(format!("page {p}"))))
}

#[test]
fn keys_page_and_zoom() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("PAGE 1 OF 3") && app.shows("LOADING") && app.shows("100%"), "{:?}", app.screen().texts());
    app.press("label:on >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:page 1") && app.shows("PAGE 2 OF 3"), "{:?}", app.screen().texts());
    app.press("label:bigger >> nth=1").unwrap();
    assert!(app.shows("125%"), "{:?}", app.screen().texts());
}
