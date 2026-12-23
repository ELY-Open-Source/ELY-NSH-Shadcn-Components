//! 0077 ProgressBar: the readout rounds the value, short of 0 and 100 until it is there; screen readers hear the same number, and none while the end is unknown.

use ely_nsh_shadcn::{ProgressBarVariant, progress_bar};
use nsh_core::prelude::*;

use crate::{COLUMN, LONG_LABEL, past_column, start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    view().child(progress_bar().label("flash").value(42.6).format("{value}%"))
}

#[test]
fn rounds_the_readout() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("43%"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("role:progressbar[flash]").unwrap());
}

#[component]
fn Ends() -> impl IntoElement {
    view()
        .child(progress_bar().label("idle").value(0.0).format("idle {value}"))
        .child(progress_bar().label("begun").value(0.2).format("begun {value}"))
        .child(progress_bar().label("nearly").value(99.7).format("nearly {value}").variant(ProgressBarVariant::Segments))
        .child(progress_bar().label("done").value(100.0).format("done {value}"))
        .child(progress_bar().label("over").value(140.0).format("over {value}"))
        .child(progress_bar().label("lost").value(f64::NAN).format("lost {value}"))
}

#[test]
fn it_reads_as_done_only_once_it_is() {
    let (app, _) = start::<Ends>();
    for readout in ["idle 0", "begun 1", "nearly 99", "done 100", "over 100", "lost 0"] {
        assert!(app.shows(readout), "{readout}: {:?}", app.screen().texts());
    }
}

#[component]
fn Endless() -> impl IntoElement {
    view().child(progress_bar().label("waiting").value(30.0).format("{value}%").variant(ProgressBarVariant::Indeterminate))
}

#[test]
fn a_wait_of_unknown_length_shows_no_number() {
    let (app, _) = crate::start_on::<Endless>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    assert!(app.screen().matches("role:progressbar[waiting]").unwrap());
    assert!(!app.shows("30%"), "{:?}", app.screen().texts());
}

#[component]
fn Column() -> impl IntoElement {
    view().w(COLUMN).child(progress_bar().label(LONG_LABEL).value(20.0).format("{value}%")).child(view().flex_row().child(progress_bar().label(LONG_LABEL).value(20.0).format("{value}%")))
}

#[test]
fn a_long_label_stays_in_its_column() {
    let app = start_desktop::<Column>();
    assert_eq!(past_column(&app), [""; 0]);
}
