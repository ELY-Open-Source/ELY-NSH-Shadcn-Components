//! 0221 Sparkline: shows the latest value and how far it moved, in the decimals its values need.

use ely_nsh_shadcn::{SparklineVariant, sparkline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(sparkline().label("jitter").values(vec![1.0, 4.0, 3.5]).unit("ps"))
        .child(sparkline().label("load").values(vec![5.0, 2.0]).variant(SparklineVariant::Bars))
        .child(sparkline().label("noise").values(vec![0.1, 0.3]))
        .child(sparkline().label("one").values(vec![7.0]))
        .child(sparkline().label("none"))
}

#[test]
fn latest_value_and_change() {
    let (app, _) = start::<Probe>();
    let texts = app.screen().texts();
    assert!(texts.contains(&"3.5 ps") && texts.contains(&"+2.5") && texts.contains(&"−3"), "{texts:?}");
    assert!(texts.contains(&"+0.2"), "the change shows the noise of its floats: {texts:?}");
    assert!(texts.contains(&"7") && texts.contains(&"0") && texts.contains(&"–"), "{texts:?}");
}
