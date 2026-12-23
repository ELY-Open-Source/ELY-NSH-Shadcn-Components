//! 0124 FormSection: the header folds and opens the section and reports it; screen readers hear the state; what was typed outlives a fold; an open card's header keeps its fill under the pointer.

use ely_nsh_shadcn::{FormSectionVariant, form_section};
use nsh_core::prelude::*;

use crate::{start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let open = signal(String::from("none"));
    view()
        .child(form_section().title("preamp").index("01").expand("open {name}").collapse("close {name}").child(text("gain")).on_toggle(move |o: &bool| open.set(o.to_string())))
        .child(text(move || format!("open:{}", open.get())))
}

#[test]
fn the_header_toggles() {
    let (mut app, _) = start::<Probe>();
    assert_eq!(app.screen().accessibility_state("label:open preamp").unwrap().expanded, Some(false));
    app.press("label:open preamp").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("open:true"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().accessibility_state("label:close preamp").unwrap().expanded, Some(true));
    app.press("label:close preamp").unwrap();
    assert!(app.settle());
    assert!(app.shows("open:false"));
}

#[component]
fn Typed() -> impl IntoElement {
    view().child(form_section().title("preamp").expand("open").collapse("close").expanded(true).child(nsh_base::input().label("gain").h(px(44.0))))
}

#[test]
fn what_was_typed_outlives_a_fold() {
    let (mut app, _) = start::<Typed>();
    app.type_text("label:gain", "12").unwrap();
    app.press("label:close").unwrap();
    assert!(app.settle());
    assert!(app.screen().layout("label:gain").unwrap().is_none_or(|l| l.hidden), "a folded field shows");
    app.press("label:open").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().input_text("label:gain").unwrap(), Some("12"));
}

#[component]
fn Card() -> impl IntoElement {
    view().child(form_section().title("preamp").expand("open {name}").collapse("close {name}").expanded(true).variant(FormSectionVariant::Card).child(text("gain"))).child(text("rest"))
}

#[test]
fn an_open_cards_header_keeps_its_fill_under_the_pointer() {
    let mut app = start_desktop::<Card>();
    app.hover("text:rest").unwrap();
    assert!(app.settle());
    let header = format!("view:{}", app.screen().press_target("label:close preamp").unwrap().unwrap());
    let resting = app.screen().view_style(&header).unwrap().unwrap().background_color;
    app.hover("label:close preamp").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().view_style(&header).unwrap().unwrap().background_color, resting, "the header turns gray under the pointer inside its card");
}
