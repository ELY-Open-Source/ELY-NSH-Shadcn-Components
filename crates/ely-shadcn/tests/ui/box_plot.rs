//! 0223 BoxPlot: a finger or the keys read a group's five numbers by name, an outlier left past the whisker.

use ely_nsh_shadcn::{BoxPlotVariant, box_plot};
use nsh_core::prelude::*;
use nsh_testing::DragOptions;

use crate::{start, start_desktop};

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(box_plot().label("spread").groups(names("ch1 ch2")).values(vec![vec![1.0, 2.0, 3.0, 4.0, 5.0, 40.0], vec![2.0, 4.0]]).unit("mv").stats(names("low q1 mid q3 high")).on_hover(move |i: &Option<u32>| said.set(format!("{i:?}"))))
        .child(box_plot().label("dots").groups(names("a")).values(vec![vec![1.0, 2.0]]).variant(BoxPlotVariant::Points))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_finger_reads_a_group() {
    let (mut app, _) = start::<Probe>();
    app.drag_and_hold("id:scrub >> nth=0", point(px(-400.0), px(0.0)), DragOptions::default()).unwrap();
    assert!(app.shows("said:Some(0)") && app.shows("mid") && app.shows("3.50 mv") && app.shows("high") && app.shows("5.00 mv") && !app.shows("40.00 mv"), "{:?}", app.screen().texts());
}

#[component]
fn Odd() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(box_plot().label("odd").groups(names("none same one")).values(vec![vec![], vec![2.0, 2.0, 2.0], vec![3.0]]).on_hover(move |i: &Option<u32>| said.set(format!("{i:?}"))))
        .child(box_plot().label("empty"))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn the_pointer_reads_a_group_and_one_without_samples_shows_dashes() {
    let mut app = start_desktop::<Odd>();
    app.hover("role:image[odd]").unwrap();
    assert!(app.shows("said:Some(1)") && app.shows("2"), "{:?}", app.screen().texts());
    app.press_key("tab").unwrap();
    app.press_key("home").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:Some(0)") && app.shows("–"), "{:?}", app.screen().texts());
    assert!(!app.screen().texts().iter().any(|t| t.contains("NaN")), "{:?}", app.screen().texts());
}
