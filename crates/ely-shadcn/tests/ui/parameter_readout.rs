//! 0330 ParameterReadout: a press selects the next parameter; a changed value is spoken as edited.

use ely_nsh_shadcn::parameter_readout;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            parameter_readout()
                .label("voice")
                .names(vec!["CUT".into(), "RES".into()])
                .values(vec![0.5, 0.25])
                .stored(vec![0.5, 0.3])
                .labels(vec!["{name}: {value}".into(), "EDITED".into()])
                .on_select(move |i: &u32| said.set(format!("select {i}"))),
        )
}

#[test]
fn press_selects_next_and_edited_is_spoken() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("CUT: 50"), "{:?}", app.screen().texts());
    app.press("label:voice CUT: 50").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:select 1") && app.shows("RES: 25"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:voice RES: 25 EDITED").unwrap());
}

#[component]
fn Braced() -> impl IntoElement {
    view().child(parameter_readout().label("voice").names(vec!["{value}".into()]).values(vec![0.5]).stored(vec![0.5]).labels(vec!["{name}: {value}".into()]))
}

#[test]
fn a_name_that_reads_like_a_key_stays_as_it_is() {
    let (app, _) = start::<Braced>();
    assert!(app.shows("{value}: 50"), "{:?}", app.screen().texts());
}
