//! 0226 SankeyChart: how much flows from node to node, as ribbons as wide as their values.

use nsh_base::plot::{AppearKey, PlotAccessibilityValue, RowClass, SankeyLinkClass, SankeyLinks, SankeyValueLabel};
use nsh_core::{
    element::{RowText, StyleRefinement},
    prelude::*,
};

use crate::{
    adaptive::{touch_height, touch_min},
    styled::{
        chart_legend::{Mark, WASH, key, pick, picked_name, series_class},
        chart_tooltip::Entry,
        line_chart::{HEIGHT, chart, figure, places, plot_motion, rows, summary},
        look::ringed,
        text::{measure, typeset},
    },
    tokens::{color, opacity, radius, size, space, stroke, text},
};

/// The look of a [`SankeyChart`]; `flow` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SankeyChartVariant {
    /// Ribbons washed in the color of the node they leave.
    #[default]
    Flow,
    /// Ribbons drawn as outlines.
    Outline,
}

/// The props of [`SankeyChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SankeyChartProps {
    /// The title; screen readers name the chart by it.
    pub label: Prop<SharedString>,
    /// The nodes' names; their order gives them their colors.
    #[prop(default)]
    pub nodes: Prop<Vec<SharedString>>,
    /// The flows, each `[from, to, value]`, the nodes by index.
    #[prop(default)]
    pub links: Prop<Vec<Vec<f64>>>,
    /// The unit after each value.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SankeyChartVariant>,
}

/// What a [`SankeyChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SankeyChartEvent {
    /// Another node is under the pointer, the arrow keys, or picked by its name: its index, or `null` when none is.
    #[args(index)]
    Hover(Option<u32>),
}

/// A flow: the node it leaves, the node it enters and its value.
type Flow = (usize, usize, f64);

/// The flows between two of `nodes` nodes that carry something.
fn flows(links: &[Vec<f64>], nodes: usize) -> Vec<Flow> {
    let node = |v: f64| (v >= 0.0 && v < nodes as f64).then_some(v as usize);
    let flow = |l: &Vec<f64>| match l[..] {
        [from, to, value, ..] if value > 0.0 && value.is_finite() => Some((node(from)?, node(to)?, value)),
        _ => None,
    };
    links.iter().filter_map(flow).collect()
}

/// A node by what flows into it and out of it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Node {
    into: f64,
    out: f64,
}

impl Node {
    fn of(flows: &[Flow], i: usize) -> Self {
        let add = |node: Self, (from, to, value): &Flow| Self { into: node.into + if *to == i { *value } else { 0.0 }, out: node.out + if *from == i { *value } else { 0.0 } };
        flows.iter().fold(Self::default(), add)
    }

    fn value(self) -> f64 {
        self.into.max(self.out)
    }
}

/// Ribbons that draw in once and then follow their data; the node under the pointer or the arrow keys, or on touch screens picked by its name below, reads its value while the flows that miss it step back.
#[component]
pub fn SankeyChart(props: SankeyChartProps, cx: Scope<SankeyChartEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let report = move |row: Option<u32>| {
        hovered.set(row);
        cx.emit(SankeyChartEvent::Hover(row));
    };
    let count = computed(move || props.nodes.with(Vec::len));
    let flows = computed(move || props.links.with(|l| flows(l, count.get())));
    let nodes = computed(move || flows.with(|f| (0..count.get()).map(|i| Node::of(f, i)).collect::<Vec<_>>()));
    let row = move || hovered.get().map(|r| r as usize).filter(|r| *r < count.get());
    let name = move |i: usize| props.nodes.with(|n| n.get(i).cloned().unwrap_or_default());
    let digits = computed(move || flows.with(|f| places(f.iter().map(|f| f.2))));
    let worth = move |value: f64| figure(value, digits.get(), &props.unit.get());
    let reading = computed(move || match row() {
        Some(i) => Entry { mark: None, name: name(i), value: worth(nodes.with(|n| n[i].value())) },
        None => Entry { value: worth(nodes.with(|n| n.iter().filter(|n| n.into == 0.0).map(|n| n.out).sum())), ..Entry::default() },
    });
    // The labels stand outside the plot: left of the sources, right of the ends, over the nodes between.
    let room = computed(move || {
        nodes.with(|n| {
            let label = |(i, node): (usize, &Node)| measure(&name(i), text::CAPTION).max(measure(&worth(node.value()), text::CAPTION)) + space::S2.0;
            let widest = |side: fn(&Node) -> bool| px(n.iter().enumerate().filter(|(_, n)| side(n)).map(label).fold(0.0, f32::max));
            let between = n.iter().any(|n| n.into > 0.0 && n.out > 0.0);
            (widest(|n| n.into == 0.0), widest(|n| n.into > 0.0 && n.out == 0.0), if between { text::CAPTION.line_height * 2.0 + space::S1 } else { space::S0 })
        })
    });
    let outline = move || props.variant.get() == SankeyChartVariant::Outline;
    let ribbon = move || {
        let source = move |link: usize| flows.with(|f| f.get(link).map_or(0, |f| f.0));
        let class = if outline() { RowClass::All("fill-transparent stroke-input".into()) } else { RowClass::from_fn(move |link| series_class(source(link), WASH)) };
        Some(SankeyLinkClass::from(class))
    };
    let sankey = nsh_base::plot::sankey()
        .links(move || SankeyLinks::new(flows.get()))
        .node_width(space::S1_5)
        .node_padding(space::S4)
        .node_corner_radius(space::S0_5)
        .min_link_width(stroke::BORDER)
        .node_class(Some(RowClass::from_fn(|i| series_class(i, 1.0))))
        .link_class(ribbon)
        .link_style(|s: StyleRefinement| s.stroke_width(stroke::BORDER))
        .hover_dim(Percentage(opacity::DISABLED))
        .node_label(Some(RowText::from_fn(name)))
        .value_label(Some(SankeyValueLabel::from_fn(move |_, v| worth(v))))
        .node_label_style(|s: StyleRefinement| typeset(s, text::CAPTION).px(space::S2).py(space::S0_5).text_color(color::foreground))
        .value_label_style(|s: StyleRefinement| s.tabular_nums().text_color(color::muted_foreground));
    let plot = nsh_base::plot::plot()
        .data(move || rows(&[vec![0.0; count.get()]]))
        .accessibility_label(move || Some(props.label.get()))
        .accessibility_value(move || Some(PlotAccessibilityValue { text: row().map(|_| reading.with(Entry::spoken)), ..PlotAccessibilityValue::default() }))
        .motion(plot_motion())
        .appear_generation(Some(AppearKey::from(0u32)))
        .w_full()
        .h(HEIGHT)
        .rounded(radius::SM)
        .focus_visible(ringed)
        .on_hover_change(move |index: &Option<u32>| report(*index))
        .child(sankey);
    let node = move |i: usize| {
        let on = move || row() == Some(i);
        pick(move || name(i), on, move |next| report(next.then_some(i as u32)))
            .h(touch_height(size::CONTROL_SMALL))
            .min_w(touch_min())
            .max_w(relative(1.0))
            .child(key(i, Mark::Swatch))
            .child(picked_name(move || name(i), on).flex_shrink(1.0))
    };
    // A finger cannot point at a node; a mouse and the keys reach every one of them in the plot.
    let list = (!is_desktop()).then(|| view().flex_row().flex_wrap().gap_x(space::S1).child(each(move || (0..count.get()).collect::<Vec<_>>(), |i| *i, move |i, _| node(i.get_untracked()))));
    let plot = view().pl(move || room.get().0).pr(move || room.get().1).pt(move || room.get().2).child(plot);
    chart(summary(props.label, move || reading.get()), view().gap(space::S2).child(plot).children(list))
}
