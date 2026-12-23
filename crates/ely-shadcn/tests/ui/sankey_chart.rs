//! 0226 SankeyChart: labels its nodes inside its box; on touch screens a name picks a node, elsewhere the pointer and the keys do.

use ely_nsh_shadcn::{SankeyChartVariant, sankey_chart};
use nsh_core::prelude::*;

use crate::{start, start_desktop};

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(sankey_chart().label("flow").nodes(names("xlr line bus")).links(vec![vec![0.0, 2.0, 6.5], vec![1.0, 2.0, 4.0]]).unit("ch").on_hover(move |i: &Option<u32>| said.set(format!("{i:?}"))))
        .child(sankey_chart().label("outline").nodes(names("a b")).links(vec![vec![0.0, 1.0, 1.0]]).variant(SankeyChartVariant::Outline))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_name_reads_a_node() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("xlr") && app.shows("bus") && app.shows("6.5 ch"), "{:?}", app.screen().texts());
    app.press("label:line").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Some(1)"), "{:?}", app.screen().texts());
    let plot = app.screen().accessibility(Some("role:image[flow]")).unwrap().expect("the plot is an image");
    assert_eq!(plot.value.as_deref(), Some("line 4.0 ch"));
    app.press("label:line").unwrap();
    assert!(app.shows("said:None"), "{:?}", app.screen().texts());
}

#[test]
fn a_desktop_needs_no_list_since_the_keys_reach_every_node() {
    let mut app = start_desktop::<Probe>();
    assert_eq!(app.screen().count("label:line"), Ok(0));
    app.press_key("tab").unwrap();
    app.press_key("end").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:Some(2)"), "{:?}", app.screen().texts());
}

#[component]
fn Chain() -> impl IntoElement {
    view().child(sankey_chart().label("chain").nodes(names("intake middle outlet")).links(vec![vec![0.0, 1.0, 5.0], vec![1.0, 2.0, 5.0]]))
}

#[test]
fn its_labels_stay_inside_it() {
    let (app, _) = start::<Chain>();
    let texts: Vec<(String, Bounds<Points>)> = app.screen().layout_nodes().into_iter().filter_map(|n| n.text.map(|t| (t.text.text.to_lowercase(), n.bounds))).collect();
    for (name, b) in &texts {
        assert!(b.origin.x.0 >= -0.5 && b.origin.x.0 + b.size.width.0 <= crate::SCREEN.width.0 + 0.5, "{name} hangs outside at {b:?}");
    }
    let caption = texts.iter().find(|(t, _)| t == "chain").expect("the caption shows").1;
    let middle = texts.iter().filter(|(t, _)| t == "middle").map(|(_, b)| b.origin.y.0).fold(f32::MAX, f32::min);
    assert!(middle >= caption.origin.y.0 + caption.size.height.0, "the middle node's label {middle} reaches the caption {caption:?}");
}

#[component]
fn Odd() -> impl IntoElement {
    view()
        .child(sankey_chart().label("odd").nodes(names("a b")).links(vec![vec![0.0, 1.0, 3.0], vec![0.0, 9.0, 5.0], vec![-1.0, 1.0, 2.0], vec![0.0], vec![0.0, 1.0, f64::NAN]]))
        .child(sankey_chart().label("none"))
}

#[test]
fn a_flow_to_a_node_that_is_not_there_is_left_out() {
    let (app, _) = start::<Odd>();
    assert!(app.shows("3") && !app.shows("8") && !app.shows("5"), "{:?}", app.screen().texts());
}
