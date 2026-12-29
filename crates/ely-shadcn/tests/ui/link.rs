//! 0066 Link: a press and Enter report it; screen readers hear a link; touches reach it 44 pt around while its line stays as high as text.

use ely_nsh_shadcn::{LinkVariant, Size, checkbox, link, switch, toggle_chip, tokens::{size, text}};
use nsh_core::{ViewKind, platform::Os, prelude::*};

use crate::{frame, start, touch_target};

#[component]
fn Probe() -> impl IntoElement {
    let count = signal(0);
    view().child(link().text("reference").on_press(move || count.update(|c| *c += 1))).child(text(move || format!("presses:{}", count.get())))
}

#[test]
fn press_and_enter_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("role:link[reference]").unwrap());
    app.press("label:reference").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("presses:1"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("presses:2"), "{:?}", app.screen().texts());
}

#[component]
fn Among() -> impl IntoElement {
    view()
        .p(px(40.0))
        .items_start()
        .child(link().text("go"))
        .child(text("a line of text"))
        .child(link().text("docs").href("https://nsh.dev/docs").variant(LinkVariant::External))
        .child(link().text("closed").disabled(true))
}

#[test]
fn touches_reach_a_short_link_while_its_line_stays_low() {
    let (app, seen) = start::<Among>();
    for name in ["go", "docs"] {
        let target = touch_target(&app, &seen, &format!("label:{name}"));
        assert!(target.width >= size::TOUCH_MIN && target.height >= size::TOUCH_MIN, "{name}: {target:?}");
        let drawn = frame(&seen, app.screen().press_target(&format!("label:{name}")).unwrap().unwrap());
        assert_eq!(drawn.size.height, text::LABEL.line_height, "{name} makes its line higher");
    }
}

#[test]
fn only_a_link_out_of_the_app_has_an_arrow_and_opens_its_address() {
    let (mut app, _) = start::<Among>();
    assert_eq!(app.screen().layout_nodes().iter().filter(|n| n.kind == ViewKind::Canvas).count(), 1);
    app.press("label:docs").unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(app.screen().opened_urls(), ["https://nsh.dev/docs"]);
    assert!(!app.screen().enabled("label:closed").unwrap());
}

/// Each link with, right under it, a control that takes no press.
#[component]
fn Above() -> impl IntoElement {
    let pair = |name: &'static str| view().items_start().mb(px(40.0)).child(link().text(name));
    view()
        .p(px(40.0))
        .child(pair("checkbox").child(checkbox().label("off").disabled(true)))
        .child(pair("switch").child(switch().label("off").disabled(true)))
        .child(pair("chip").child(toggle_chip().label("off").size(Size::Small).disabled(true)))
}

#[test]
fn a_control_that_takes_no_press_leaves_the_link_above_it_alone() {
    let (mut app, _) = start::<Above>();
    let covered: Vec<_> = ["checkbox", "switch", "chip"].into_iter().filter_map(|name| app.press(&format!("role:link[{name}]")).err()).collect();
    assert!(covered.is_empty(), "{covered:?}");
}
