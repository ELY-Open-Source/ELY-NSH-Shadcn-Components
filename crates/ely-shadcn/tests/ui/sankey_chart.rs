//! 0226 SankeyChart: labels its nodes inside its box; a chip picks a node and the readout gives its throughput.

use ely_nsh_shadcn::{SankeyChartVariant, sankey_chart};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(sankey_chart().label("flow").nodes(names("xlr line bus")).links(vec![vec![0.0, 2.0, 6.0], vec![1.0, 2.0, 4.0]]).unit("ch").on_hover(move |i: &Option<u32>| said.set(format!("{i:?}"))))
        .child(sankey_chart().label("ruled").nodes(names("a b")).links(vec![vec![0.0, 1.0, 1.0]]).variant(SankeyChartVariant::Ruled))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_chip_reads_a_node() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("XLR") && app.shows("BUS"), "{:?}", app.screen().texts());
    app.press("label:bus").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Some(2)") && app.shows("10.0 CH"), "{:?}", app.screen().texts());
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
