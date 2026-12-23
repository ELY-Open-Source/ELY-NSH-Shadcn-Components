//! 0223 BoxPlot: per group whiskers to 1.5 IQR, outlier rings, a box over the quartiles and a vermilion median (reference image 9 tolerance bands, image 8 grid).

use nsh_base::plot::{AppearKey, AxisPlacement, BandScale, BarBase, DotRadius, Scale, TickFormat};
use nsh_core::{element::RowAccessor, prelude::*};

use crate::{
    adaptive::touch_height,
    styled::{
        line_chart::{HEIGHT, axis_room, chart_header, even, key, plot_motion, rows, scrub, tick_style},
        text::typeset,
    },
    tokens::{color, space, stroke, text},
};

/// The look of a [`BoxPlot`]; `box` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BoxPlotVariant {
    /// Outlined boxes.
    #[default]
    Box,
    /// The samples as dots over the whisker, no box.
    Points,
}

/// The props of [`BoxPlot`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BoxPlotProps {
    /// The caption; screen readers name the chart by it.
    pub label: Prop<SharedString>,
    /// The group names along the bottom axis.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// Each group's samples.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The unit after each value.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BoxPlotVariant>,
}

/// What a [`BoxPlot`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BoxPlotEvent {
    /// The cross line moved to another group; `null` once the pointer leaves.
    #[args(index)]
    Hover(Option<u32>),
}

/// The fields of a group's row: low whisker, lower quartile, median, upper quartile, high whisker, then the median band's two edges.
const STATS: usize = 7;
/// Samples drawn as dots per group, at most.
const DOTS: usize = 24;
/// The median band's half height, a share of the whole range.
const MEDIAN: f64 = 0.006;
/// Whisker reach past the quartiles, in interquartile ranges (Tukey).
const FENCE: f64 = 1.5;

/// The `q` quantile of sorted `s`, linear between neighbors.
fn quantile(s: &[f64], q: f64) -> f64 {
    let at = q * (s.len() - 1) as f64;
    let (lo, hi) = (at.floor() as usize, at.ceil() as usize);
    s[lo] + (s[hi] - s[lo]) * (at - lo as f64)
}

/// The columns: [`STATS`] fields, up to [`DOTS`] samples, then those samples past the fences; a row per group.
fn columns(groups: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let span = groups.iter().flatten().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
    let half = (span.1 - span.0).abs() * MEDIAN;
    let mut out = vec![Vec::new(); STATS + 2 * DOTS];
    for g in groups {
        let mut s = g.clone();
        s.sort_by(f64::total_cmp);
        let (q1, q3) = if s.is_empty() { (f64::NAN, f64::NAN) } else { (quantile(&s, 0.25), quantile(&s, 0.75)) };
        let fence = (q1 - (q3 - q1) * FENCE, q3 + (q3 - q1) * FENCE);
        let inside = |v: &&f64| **v >= fence.0 && **v <= fence.1;
        let stats = if s.is_empty() { [f64::NAN; 5] } else { [*s.iter().find(inside).unwrap_or(&q1), q1, quantile(&s, 0.5), q3, *s.iter().rev().find(inside).unwrap_or(&q3)] };
        for (i, v) in stats.iter().chain([stats[2] - half, stats[2] + half].iter()).enumerate() {
            out[i].push(*v);
        }
        for j in 0..DOTS {
            let v = g.get(j).copied().unwrap_or(f64::NAN);
            out[STATS + j].push(v);
            out[STATS + DOTS + j].push(if v < fence.0 || v > fence.1 { v } else { f64::NAN });
        }
    }
    out
}

/// A box plot: whiskers, boxes and outlier rings grow out of their medians' rows one after another; the cross line reads the group's five numbers, median in accent.
#[component]
pub fn BoxPlot(props: BoxPlotProps, cx: Scope<BoxPlotEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let table = computed(move || props.values.with(|v| columns(v)));
    let stat = move |field: usize, group: usize| table.with(|t| t[field].get(group).copied().unwrap_or(f64::NAN));
    let readout = dynamic(move || {
        view().flex_row().items_center().gap(space::S2).children(hovered.get().map(|g| {
            let g = g as usize;
            let unit = props.unit.get();
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(typeset(text(props.groups.with(|n| n.get(g).cloned().unwrap_or_default())), text::MICRO).uppercase().text_color(color::muted_foreground))
                .child(view().flex_row().border(stroke::HAIRLINE).border_color(color::border).children((0..5).map(move |i| {
                    let cell = typeset(text(format!("{:.1}", stat(i, g))), text::LABEL).px(space::S1).text_color(if i == 2 { color::accent } else { color::foreground });
                    if i == 0 { cell } else { cell.border_l(stroke::HAIRLINE).border_color(color::border) }
                })))
                .child(typeset(text(unit), text::MICRO).uppercase().text_color(color::muted_foreground))
        }))
    });
    let report = move |row: Option<u32>| {
        hovered.set(row);
        cx.emit(BoxPlotEvent::Hover(row));
    };
    let chart = dynamic(move || {
        let points = props.variant.get() == BoxPlotVariant::Points;
        let mut band = BandScale::default();
        band.padding_inner = Percentage(0.4);
        band.padding_outer = Percentage(0.2);
        let field = |i: usize| RowAccessor::key(key(i));
        view()
            .relative()
            .ml(move || props.values.with(|v| axis_room(v.iter().flatten().copied(), 4)))
            .mb(text::MICRO.line_height)
            .child(
                nsh_base::plot::plot()
                    .data(move || table.with(|t| rows(t)))
                    .y(Some(field(2)))
                    .x_scale(Some(Scale::Band(band)))
                    .accessibility_label(move || Some(props.label.get()))
                    .motion(plot_motion())
                    .appear_generation(Some(AppearKey::from(0u32)))
                    .w_full()
                    .h(touch_height(HEIGHT))
                    .cross_line_style(|s| s.w(stroke::HAIRLINE).bg(color::accent))
                    .on_hover_change(move |index: &Option<u32>| report(*index))
                    .child(nsh_base::plot::grid().ticks(4).stroke_color(color::border).stroke_width(stroke::HAIRLINE))
                    .child(nsh_base::plot::rule().value(field(4)).base(BarBase::Row(field(0))).stagger(Percentage(0.5)).stroke_color(color::foreground).stroke_width(stroke::HAIRLINE))
                    .children((!points).then(|| nsh_base::plot::bar().value(field(3)).base(BarBase::Row(field(1))).stagger(Percentage(0.5)).inactive_opacity(Some(Percentage(0.4))).fill_color(color::card).stroke_color(color::foreground).stroke_width(stroke::BORDER)))
                    .children((0..DOTS).filter(|_| points).map(move |j| nsh_base::plot::dot().value(field(STATS + j)).r(DotRadius::Points(stroke::BORDER)).stagger(Percentage(0.6)).fill_color(color::foreground)))
                    .children((0..DOTS).filter(|_| !points).map(move |j| nsh_base::plot::dot().value(field(STATS + DOTS + j)).r(DotRadius::Points(space::S1)).stagger(Percentage(0.6)).fill_color(color::card).stroke_color(color::accent).stroke_width(stroke::BORDER)))
                    .child(nsh_base::plot::bar().value(field(6)).base(BarBase::Row(field(5))).stagger(Percentage(0.5)).fill_color(color::accent))
                    .child(nsh_base::plot::plot_axis().placement(AxisPlacement::Left).ticks(4).label_style(tick_style()).line_style(|s| s.bg(color::foreground)))
                    .child(nsh_base::plot::plot_axis().placement(AxisPlacement::Bottom).format(TickFormat::from_fn(move |_, i| props.groups.with(|g| g.get(i).cloned().unwrap_or_default()))).label_style(tick_style()).line_style(|s| s.bg(color::foreground))),
            )
            .child(scrub(move |at| even(props.values.with_untracked(Vec::len), true, at), report))
    });
    view()
        .gap(space::S2)
        .flex_shrink(1.0)
        .min_h(auto())
        .max_w(relative(1.0))
        .child(chart_header(props.label, readout))
        .child(chart)
}
