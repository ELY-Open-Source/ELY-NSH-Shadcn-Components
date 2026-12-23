//! 0217 ScatterChart: points on two linear axes, one color per series, a readout of the point under the pointer (reference image 5 XY trace, image 1 dot matrix).

use nsh_base::plot::{AppearKey, AxisPlacement, DotRadius, RadiusScale, Scale};
use nsh_core::{element::RowAccessor, prelude::*};

use crate::{
    adaptive::touch_height,
    styled::{
        line_chart::{HEIGHT, axis_room, chart_header, ink, key, plot_motion, reading, rows, scrub, tick_style},
        text::typeset,
    },
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`ScatterChart`]; `scatter` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ScatterChartVariant {
    /// Points of one size.
    #[default]
    Scatter,
    /// Alias 0218 BubbleChart: each point sized by its third value.
    Bubble,
}

/// The props of [`ScatterChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScatterChartProps {
    /// The caption; screen readers name the chart by it.
    pub label: Prop<SharedString>,
    /// The series names.
    #[prop(default)]
    pub series: Prop<Vec<SharedString>>,
    /// The points: `[series, x, y, size]`.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// The units of x and y.
    #[prop(default)]
    pub units: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ScatterChartVariant>,
}

/// What a [`ScatterChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScatterChartEvent {
    /// Another point is under the pointer, by its place in `points`; `null` when none.
    #[args(index)]
    Hover(Option<u32>),
}

/// The points in x order with their places in `points`, and the x extent.
fn sorted(points: &[Vec<f64>]) -> (Vec<(usize, Vec<f64>)>, [f64; 2]) {
    let mut all: Vec<(usize, Vec<f64>)> = points.iter().cloned().enumerate().filter(|(_, p)| p.len() >= 3).collect();
    all.sort_by(|a, b| a.1[1].total_cmp(&b.1[1]));
    let lo = all.first().map_or(0.0, |p| p.1[1]);
    let hi = all.last().map_or(1.0, |p| p.1[1]);
    (all, [lo, if hi > lo { hi } else { lo + 1.0 }])
}

/// Points that pop in one after another; the one under the pointer or the finger reads out its series, x and y.
#[component]
pub fn ScatterChart(props: ScatterChartProps, cx: Scope<ScatterChartEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let order = computed(move || props.points.with(|p| sorted(p)));
    let groups = computed(move || props.series.with(Vec::len).max(1));
    let unit = move |i: usize| props.units.with(|u| u.get(i).cloned().unwrap_or_default());
    let readout = dynamic(move || {
        let picked = hovered.get().and_then(|row| order.with(|(all, _)| all.get(row as usize).cloned()));
        view().flex_row().items_center().gap(space::S2).children(picked.map(|(_, p)| {
            let s = p[0].max(0.0) as usize;
            view()
                .flex_row()
                .items_center()
                .gap(space::S1)
                .child(view().size(space::S2).rounded(radius::NONE).bg(move || ink(s)))
                .child(typeset(text(props.series.with(|n| n.get(s).cloned().unwrap_or_default())), text::MICRO).uppercase().text_color(color::muted_foreground))
                .child(typeset(text(format!("{} · {}", reading(p[1], &unit(0)), reading(p[2], &unit(1)))), text::LABEL).text_color(color::foreground))
        }))
    });
    let report = move |row: Option<u32>| {
        hovered.set(row);
        cx.emit(ScatterChartEvent::Hover(row.and_then(|r| order.with_untracked(|(all, _)| all.get(r as usize).map(|p| p.0 as u32)))));
    };
    let nearest = move |share: f32| {
        order.with_untracked(|(all, [lo, hi])| {
            let at = lo + (hi - lo) * share as f64;
            all.iter().enumerate().min_by(|a, b| (a.1.1[1] - at).abs().total_cmp(&(b.1.1[1] - at).abs())).map(|(i, p)| (i as u32, ((p.1[1] - lo) / (hi - lo)) as f32))
        })
    };
    let chart = dynamic(move || {
        let bubble = props.variant.get() == ScatterChartVariant::Bubble;
        let domain = order.with_untracked(|(_, d)| *d);
        view()
            .relative()
            .ml(move || props.points.with(|p| axis_room(p.iter().filter_map(|q| q.get(2).copied()), 4)))
            .mb(text::MICRO.line_height)
            .child(
                nsh_base::plot::plot()
                    .data(move || {
                        order.with(|(all, _)| {
                            let column = |s: usize| all.iter().map(|p| if p.1[0] as usize == s { p.1[2] } else { f64::NAN }).collect::<Vec<_>>();
                            let mut columns = (0..groups.get()).map(column).collect::<Vec<_>>();
                            columns.push(all.iter().map(|p| p.1[1]).collect());
                            columns.push(all.iter().map(|p| p.1.get(3).copied().unwrap_or(1.0)).collect());
                            rows(&columns)
                        })
                    })
                    .x(Some(RowAccessor::key(key(groups.get()))))
                    .x_scale(Some(Scale::Linear { domain: Some(domain), reverse: false }))
                    .accessibility_label(move || Some(props.label.get()))
                    .motion(plot_motion())
                    .appear_generation(Some(AppearKey::from(0u32)))
                    .w_full()
                    .h(touch_height(HEIGHT))
                    .cross_line_style(|s| s.w(stroke::HAIRLINE).bg(color::accent))
                    .on_hover_change(move |index: &Option<u32>| report(*index))
                    .child(nsh_base::plot::grid().ticks(4).stroke_color(color::border).stroke_width(stroke::HAIRLINE))
                    .children((0..groups.get()).map(move |s| {
                        let mark = nsh_base::plot::dot().value(RowAccessor::key(key(s))).stagger(Percentage(0.6)).inactive_opacity(Some(Percentage(0.3))).fill_color(move || ink(s)).stroke_color(color::card).stroke_width(stroke::HAIRLINE);
                        if bubble {
                            let mut sizes = RadiusScale::default();
                            sizes.range = [space::S1, space::S5];
                            mark.r(DotRadius::Row(RowAccessor::key(key(groups.get() + 1)))).r_scale(Some(sizes)).opacity(0.8)
                        } else {
                            mark.r(DotRadius::Points(space::S1))
                        }
                    }))
                    .child(nsh_base::plot::plot_axis().placement(AxisPlacement::Left).ticks(4).label_style(tick_style()).line_style(|s| s.bg(color::foreground)))
                    .child(nsh_base::plot::plot_axis().placement(AxisPlacement::Bottom).ticks(5).label_style(tick_style()).line_style(|s| s.bg(color::foreground))),
            )
            .child(scrub(nearest, report))
    });
    view()
        .gap(space::S2)
        .flex_shrink(1.0)
        .min_h(auto())
        .max_w(relative(1.0))
        .child(chart_header(props.label, readout))
        .child(chart)
}
