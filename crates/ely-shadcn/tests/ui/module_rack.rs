//! 0354 ModuleRack: the free readout counts the space; with a module focused the arrows move it a slot.

use ely_nsh_shadcn::{module_rack, tokens::size};
use nsh_core::{platform::Os, prelude::*};

use crate::{MountItem, start};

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
                .labels(vec!["{n} HP".into(), "{n} HP free".into(), "{name}, {hp} HP module".into()])
                .on_move(move |ely_nsh_shadcn::ModuleRackEvent::Move(f, t): &ely_nsh_shadcn::ModuleRackEvent| said.set(format!("move {f} {t}"))),
        )
}

#[test]
fn free_space_and_keys() {
    let (mut app, seen) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("18 HP free"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:VCO, 10 HP module").unwrap());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    let from = seen.lock().unwrap().len();
    app.press_key("right").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:move 0 1"), "{:?}", app.screen().texts());
    app.press_key("right").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:move 1 2"), "{:?}", app.screen().texts());
    assert!(!seen.lock().unwrap()[from..].iter().any(|i| matches!(i, MountItem::Create { .. })), "a move made its modules anew");
}

#[component]
fn Narrow() -> impl IntoElement {
    let rack = |label: &'static str, modules: usize| {
        module_rack().label(label).modules((0..modules).map(|i| format!("{label}{i}").into()).collect::<Vec<SharedString>>()).values((0..modules).map(|i| 1 + i as u32 % 9).collect::<Vec<_>>())
    };
    view().w(px(320.0)).child(rack("a", 6)).child(rack("b", 12))
}

#[test]
fn a_finger_hits_every_module_however_narrow() {
    let (app, _) = start::<Narrow>();
    for name in (0..6).map(|i| format!("a{i}")).chain((0..12).map(|i| format!("b{i}"))) {
        let module = app.screen().layout(&format!("label:{name}")).unwrap().unwrap().bounds.size;
        assert!(module.width >= size::TOUCH_MIN, "{name} is {:?} wide", module.width);
    }
}
