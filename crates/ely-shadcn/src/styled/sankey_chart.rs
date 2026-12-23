//! 0226 SankeyChart: flows between nodes as ribbons, each tinted by its source, the rest dimmed around a picked node, its labels inside its box (reference image 3 patch cables, image 5 signal path).

use nsh_base::plot::{AppearKey, RowClass, SankeyLinkClass, SankeyLinks, SankeyValueLabel};
use nsh_core::{
    element::{RowText, StyleRefinement},
    prelude::*,
};

use crate::{
    adaptive::{touch_height, touch_min, touch_slop},
    motion::state_transition,
    styled::{
        line_chart::{HEIGHT, chart_header, fill_class, ink, plot_motion, reading, rows},
        text::typeset,
    },
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`SankeyChart`]; `flow` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SankeyChartVariant {
    /// Tinted ribbons.
    #[default]
    Flow,
    /// Ribbons drawn as hairline outlines.
    Ruled,
}

/// The props of [`SankeyChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SankeyChartProps {
    /// The caption; screen readers name the chart by it.
    pub label: Prop<SharedString>,
    /// The node names.
    #[prop(default)]
    pub nodes: Prop<Vec<SharedString>>,
    /// The flows: `[source, target, value]`, the nodes by place.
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
    /// Another node is under the pointer or picked; `null` when none.
    #[args(index)]
    Hover(Option<u32>),
}

/// The flows as the layout takes them.
fn flows(links: &[Vec<f64>]) -> Vec<(usize, usize, f64)> {
    links.iter().filter(|l| l.len() >= 3).map(|l| (l[0] as usize, l[1] as usize, l[2])).collect()
}

/// The room around the plot for the node labels that hang outside it: left of the sources, right of the sinks, above the nodes between.
fn label_room(nodes: &[SharedString], links: &[(usize, usize, f64)]) -> [Points; 3] {
    let font = format!("{} {}px {}", text::MICRO.weight, text::MICRO.size.0, text::MICRO.font);
    let into = |i: usize| links.iter().any(|l| l.1 == i);
    let out = |i: usize| links.iter().any(|l| l.0 == i);
    let label = |i: usize| {
        let (sum_in, sum_out) = links.iter().fold((0.0, 0.0), |(a, b), &(s, t, v)| (a + if t == i { v } else { 0.0 }, b + if s == i { v } else { 0.0 }));
        let name = nodes.get(i).map_or_else(String::new, |n| n.to_uppercase());
        measure_text(&font, &name).0.max(measure_text(&font, &format!("{:.0}", f64::max(sum_in, sum_out))).0) + space::S1.0 * 2.0
    };
    let widest = |pick: &dyn Fn(usize) -> bool| px((0..nodes.len()).filter(|&i| pick(i)).map(label).fold(0.0, f32::max));
    let above = if (0..nodes.len()).any(|i| into(i) && out(i)) { text::MICRO.line_height * 2.0 + space::S1 * 2.0 } else { space::S0 };
    [widest(&|i| !into(i)), widest(&|i| into(i) && !out(i)), above]
}

/// A sankey: ribbons sweep in from the sources; the pointer or a node chip picks a node, dims the flows that miss it, and reads its throughput.
#[component]
pub fn SankeyChart(props: SankeyChartProps, cx: Scope<SankeyChartEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let report = move |row: Option<u32>| {
        hovered.set(row);
        cx.emit(SankeyChartEvent::Hover(row));
    };
    let name = move |i: usize| props.nodes.with(|n| n.get(i).cloned().unwrap_or_default());
    let through = move |n: usize| {
        props.links.with(|l| {
            let all = flows(l);
            let (into, out) = all.iter().fold((0.0, 0.0), |(i, o), (s, t, v)| (i + if *t == n { *v } else { 0.0 }, o + if *s == n { *v } else { 0.0 }));
            into.max(out)
        })
    };
    let readout = dynamic(move || {
        view().flex_row().items_center().gap(space::S2).children(hovered.get().map(|n| {
            let n = n as usize;
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(view().size(space::S2).rounded(radius::NONE).bg(move || ink(n)))
                .child(typeset(text(name(n)), text::MICRO).uppercase().text_color(color::muted_foreground))
                .child(typeset(text(reading(through(n), &props.unit.get())), text::LABEL).text_color(color::foreground))
        }))
    });
    let chart = dynamic(move || {
        let ruled = props.variant.get() == SankeyChartVariant::Ruled;
        let source = move |link: usize| props.links.with_untracked(|l| flows(l).get(link).map_or(0, |f| f.0));
        let tag = |s: StyleRefinement| s.font_family(text::MICRO.font).font_weight(FontWeight(text::MICRO.weight)).text_size(text::MICRO.size).uppercase().text_color(color::foreground);
        let flows_mark = nsh_base::plot::sankey()
            .links(move || SankeyLinks::new(props.links.with(|l| flows(l))))
            .node_width(space::S2)
            .node_padding(space::S3)
            .min_link_width(stroke::HAIRLINE)
            .node_class(Some(RowClass::from_fn(fill_class)))
            .hover_dim(Percentage(0.75))
            .node_label(Some(RowText::from_fn(move |i| props.nodes.with_untracked(|n| n.get(i).cloned().unwrap_or_default()))))
            .value_label(Some(SankeyValueLabel::from_fn(|_, v| format!("{v:.0}").into())))
            .node_label_style(move |s: StyleRefinement| tag(s).p(space::S1))
            .value_label_style(move |s: StyleRefinement| tag(s).text_color(color::muted_foreground));
        let ribbons = if ruled {
            flows_mark.link_style(|s| s.fill_color(AdaptiveColor::TRANSPARENT).stroke_color(color::foreground).stroke_width(stroke::HAIRLINE))
        } else {
            flows_mark.link_class(Some(SankeyLinkClass::from(RowClass::from_fn(move |link| format!("fill-chart-{}/30", source(link) % 5 + 1).into()))))
        };
        nsh_base::plot::plot()
            .data(move || rows(&[vec![0.0; props.nodes.with(Vec::len)]]))
            .accessibility_label(move || Some(props.label.get()))
            .motion(plot_motion())
            .appear_generation(Some(AppearKey::from(0u32)))
            .w_full()
            .h(touch_height(HEIGHT))
            .on_hover_change(move |index: &Option<u32>| report(*index))
            .child(ribbons)
    });
    let room = computed(move || props.nodes.with(|n| props.links.with(|l| label_room(n, &flows(l)))));
    let chips = dynamic(move || {
        view().flex_row().flex_wrap().gap(space::S1).children((0..props.nodes.with(Vec::len)).map(|i| {
            let on = move || hovered.get() == Some(i as u32);
            state_transition(nsh_base::toggle())
                .pressed(move || on())
                .accessibility_label(move || Some(name(i)))
                .on_change(move |next: &bool| report(next.then_some(i as u32)))
                .hit_slop(touch_slop(nsh_core::Size::new(space::S9, size::CONTROL_SMALL)))
                .min_w(touch_min())
                .justify_center()
                .flex_row()
                .items_center()
                .gap(space::S1)
                .h(size::CONTROL_SMALL)
                .px(space::S2)
                .rounded(radius::NONE)
                .border(stroke::HAIRLINE)
                .border_color(move || if on() { color::accent() } else { color::border() })
                .child(view().w(stroke::BORDER).h(space::S3).bg(move || ink(i)))
                .child(typeset(text(move || name(i)), text::MICRO).uppercase().text_color(color::foreground))
        }))
    });
    view()
        .gap(space::S2)
        .flex_shrink(1.0)
        .min_h(auto())
        .max_w(relative(1.0))
        .child(chart_header(props.label, readout))
        .child(view().pl(move || room.get()[0]).pr(move || room.get()[1]).pt(move || room.get()[2]).child(chart))
        .child(chips)
}
