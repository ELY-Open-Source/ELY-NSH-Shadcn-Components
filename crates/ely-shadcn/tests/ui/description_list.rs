//! 0148 DescriptionList: each term sits by its detail; screen readers hear them as one.

use ely_nsh_shadcn::description_list;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    description_list().title("unit").terms(vec!["serial".into(), "firmware".into()]).details(vec!["EL-0042".into(), "2.4.1".into()])
}

#[test]
fn terms_meet_details() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("EL-0042") && app.shows("2.4.1") && app.shows("SERIAL"), "{:?}", app.screen().texts());
}

#[component]
fn LongPair() -> impl IntoElement {
    description_list()
        .title("application")
        .terms(vec!["Why do you want to join?".into()])
        .details(vec!["Building open-source Rust CAD tools and modular synths".into()])
}

#[test]
fn long_term_and_detail_wrap_without_crushing_words() {
    let (app, _) = start::<LongPair>();
    assert!(app.shows("Building open-source Rust CAD tools and modular synths"), "{:?}", app.screen().texts());
}
