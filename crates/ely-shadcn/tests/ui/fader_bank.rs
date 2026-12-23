//! 0307 FaderBank: the channel names show; a fader's arrow key reports its channel.

use ely_nsh_shadcn::fader_bank;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            fader_bank()
                .label("bank")
                .channels(vec!["ch 01".into(), "ch 02".into()])
                .labels(vec!["main".into(), "{value} db".into()])
                .values(vec![0.0, 0.0, 0.0])
                .on_change(move |ely_nsh_shadcn::FaderBankEvent::Change(c, v): &ely_nsh_shadcn::FaderBankEvent| said.set(format!("change {c} {v:.1}"))),
        )
}

#[test]
fn a_fader_reports_its_channel() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("ch 02"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("up").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 0 0.5"), "{:?}", app.screen().texts());
}

/// The adjustable controls without a name.
fn unnamed(seen: &crate::Seen) -> usize {
    seen.lock().unwrap().iter().filter(|i| matches!(i, nsh_core::MountItem::ViewProps { props, .. } if props.accessibility.role == nsh_core::AccessibilityRole::Adjustable && props.accessibility.label.as_ref().is_none_or(|l| l.is_empty()))).count()
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(fader_bank().label("bank").channels(vec!["ch 01".into()]))
}

#[test]
fn no_dial_without_a_name() {
    let (_app, seen) = start::<Bare>();
    assert_eq!(unnamed(&seen), 0);
}
