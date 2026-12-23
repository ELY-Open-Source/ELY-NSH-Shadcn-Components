//! 0354 ModuleRack: the free readout counts the space; with a module focused the arrows move it a slot.

use ely_nsh_shadcn::module_rack;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            module_rack()
                .label("rack")
                .modules(vec!["VCO".into(), "VCF".into(), "VCA".into()])
                .values(vec![10, 8, 6])
                .total(42)
                .labels(vec!["{n} HP".into(), "{n} HP FREE".into(), "{name}, {hp} HP module".into()])
                .on_move(move |ely_nsh_shadcn::ModuleRackEvent::Move(f, t): &ely_nsh_shadcn::ModuleRackEvent| said.set(format!("move {f} {t}"))),
        )
}

#[test]
fn free_space_and_keys() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("18 HP FREE"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:VCO, 10 HP module").unwrap());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:move 0 1"), "{:?}", app.screen().texts());
}
