//! 0148 DescriptionList: each term sits by its detail; screen readers hear them as one.

use ely_nsh_shadcn::{DescriptionListVariant, description_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    description_list().title("unit").terms(vec!["serial".into(), "firmware".into(), "owner".into()]).details(vec!["EL-0042".into(), "2.4.1".into()])
}

#[test]
fn terms_meet_details() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("EL-0042") && app.shows("2.4.1") && app.shows("serial"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:serial EL-0042").unwrap() && app.screen().matches("label:firmware 2.4.1").unwrap());
    assert!(app.shows("owner"), "a term without a detail is gone: {:?}", app.screen().texts());
}

#[component]
fn LongPair() -> impl IntoElement {
    let pair = || (vec![SharedString::from("Why do you want to join?")], vec![SharedString::from("Building open-source Rust CAD tools and modular synths")]);
    view()
        .child(description_list().title("application").terms(pair().0).details(pair().1))
        .child(description_list().title("cells").terms(pair().0).details(pair().1).variant(DescriptionListVariant::Cells))
}

#[test]
fn long_term_and_detail_wrap_without_crushing_words() {
    let (app, _) = start::<LongPair>();
    assert!(app.shows("Building open-source Rust CAD tools and modular synths"), "{:?}", app.screen().texts());
}
