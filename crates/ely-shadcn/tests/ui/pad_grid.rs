//! 0314 PadGrid: a bank key switches banks; pads report across banks.

use ely_nsh_shadcn::pad_grid;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            pad_grid()
                .label("grid")
                .pads(vec!["kick".into(), "snare".into()])
                .banks(vec!["bank a".into(), "bank b".into()])
                .labels(vec!["{name}, {bank}".into(), "vel {value}".into()])
                .on_bank(move |i: &u32| said.set(format!("bank {i}")))
                .on_hit(move |e: &ely_nsh_shadcn::PadGridEvent| {
                    if let ely_nsh_shadcn::PadGridEvent::Hit(p, _) = e {
                        said.set(format!("hit {p}"));
                    }
                }),
        )
}

#[test]
fn banks_offset_the_pads() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    app.press("label:bank b").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:bank 1"), "{:?}", app.screen().texts());
    app.press("label:snare, bank b").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:hit 3"), "{:?}", app.screen().texts());
}

#[component]
fn Braced() -> impl IntoElement {
    view().child(pad_grid().label("grid").pads(vec!["kick".into()]).banks(vec!["{name}".into()]).labels(vec!["{name}, {bank}".into()]))
}

#[test]
fn a_bank_that_reads_like_a_key_stays_as_it_is() {
    let (mut app, _) = start::<Braced>();
    app.press("label:kick, {name}").unwrap();
    assert!(app.settle());
    assert!(app.shows("kick"), "{:?}", app.screen().texts());
    assert!(!app.shows("kick · "), "{:?}", app.screen().texts());
}
