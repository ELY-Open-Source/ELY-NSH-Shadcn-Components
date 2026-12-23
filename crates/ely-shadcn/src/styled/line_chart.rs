//! 0211 LineChart: series traced over a hairline grid with a live readout of the row under the cross line (reference image 5 trace, image 8 grid).

use nsh_base::plot::{AppearKey, AxisPlacement, Curve, PlotMotion, TickFormat};
use nsh_core::{
    TransformKind,
    element::{RowAccessor, Rows, Style, StyleRefinement, Timing},
    prelude::*,
};

use crate::{
    adaptive::touch_height,
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`LineChart`]; `line` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LineChartVariant {
    /// Straight traces with square hover marks.
    #[default]
    Line,
    /// Alias 0212 AreaChart: each trace fills down to the baseline.
    Area,
}

/// The props of [`LineChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LineChartProps {
    /// The caption; screen readers name the chart by it.
    pub label: Prop<SharedString>,
    /// The series names, one per trace.
    #[prop(default)]
    pub series: Prop<Vec<SharedString>>,
    /// Each series' values, one per row.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The row names along the bottom axis.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The unit after each value.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LineChartVariant>,
}

/// What a [`LineChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LineChartEvent {
    /// The cross line moved to another row; `null` once the pointer leaves.
    #[args(index)]
    Hover(Option<u32>),
}

/// The plot height of the charts.
pub(crate) const HEIGHT: Points = Points(space::S9.0 * 3.0);

/// The field of series `i` in [`rows`].
pub(crate) fn key(i: usize) -> SharedString {
    format!("s{i}").into()
}

/// One row per value, one field per series.
pub(crate) fn rows(values: &[Vec<f64>]) -> Rows {
    let len = values.iter().map(Vec::len).max().unwrap_or(0);
    Rows::from_columns(len, values.iter().enumerate().map(|(i, v)| (key(i), v.clone())))
}

/// The chart color of series `i`, cycling the five theme roles.
pub(crate) fn ink(i: usize) -> AdaptiveColor {
    [color::chart_1, color::chart_2, color::chart_3, color::chart_4, color::chart_5][i % 5]()
}

/// The theme class filling a mark with series `i`'s color.
pub(crate) fn fill_class(i: usize) -> SharedString {
    format!("fill-chart-{}", i % 5 + 1).into()
}

/// Marks draw in over `EMPHASIS`, reshape over `SLOW`, the hover fades over `FAST`.
pub(crate) fn plot_motion() -> PlotMotion {
    PlotMotion {
        appear: Some(Timing::new(motion::EMPHASIS, motion::OUT)),
        update: Some(Timing::new(motion::SLOW, motion::OUT)),
        enter: Some(Timing::new(motion::FAST, motion::OUT)),
        exit: Some(Timing::new(motion::FAST, motion::OUT)),
        pointer: None,
    }
}

/// Axis and value labels: dot-matrix micro type, muted.
pub(crate) fn tick_style() -> Style {
    let t = text::MICRO;
    Style::from(StyleRefinement::default().font_family(t.font).font_weight(FontWeight(t.weight)).text_size(t.size).text_color(color::muted_foreground))
}

/// The room beside the plot an outside value axis's labels take: the widest text d3's default format writes for about `ticks` ticks over the values' extent, with zero or without, and a gap.
pub(crate) fn axis_room(values: impl Iterator<Item = f64>, ticks: u32) -> Points {
    let (lo, hi) = values.filter(|v| v.is_finite()).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
    if lo > hi {
        return space::S0;
    }
    let font = format!("{} {}px {}", text::MICRO.weight, text::MICRO.size.0, text::MICRO.font);
    let widest = |lo: f64, hi: f64| {
        let places = decimals(lo, hi, f64::from(ticks));
        measure_text(&font, &tick_text(lo, places)).0.max(measure_text(&font, &tick_text(hi, places)).0)
    };
    px(widest(lo, hi).max(widest(lo.min(0.0), hi.max(0.0))) + space::S1.0)
}

/// The decimals d3's default tick format writes for about `count` ticks over `lo` to `hi`: as many as the tick step needs, or the value needs when the two are one.
fn decimals(lo: f64, hi: f64, count: f64) -> usize {
    if hi <= lo {
        return (0..6).find(|&p| ((lo * 10f64.powi(p)).round() / 10f64.powi(p) - lo).abs() < 1e-9).unwrap_or(6) as usize;
    }
    let raw = (hi - lo) / count;
    let power = 10f64.powf(raw.log10().floor());
    let error = raw / power;
    let step = power * if error >= 50f64.sqrt() { 10.0 } else if error >= 10f64.sqrt() { 5.0 } else if error >= 2f64.sqrt() { 2.0 } else { 1.0 };
    (-step.log10().floor()).max(0.0) as usize
}

/// A tick's text as d3's default format writes it: `places` decimals, thousands grouped by commas, a minus sign below zero.
fn tick_text(value: f64, places: usize) -> String {
    let fixed = format!("{:.*}", places, value.abs());
    let (whole, rest) = fixed.split_at(fixed.find('.').unwrap_or(fixed.len()));
    let mut out = String::from(if value < 0.0 { "\u{2212}" } else { "" });
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out + rest
}

/// A chart's title and readout: side by side while both fit, the readout wrapping under the title on narrow screens.
pub(crate) fn chart_header(label: Prop<SharedString>, readout: impl IntoElement) -> View {
    view()
        .flex_row()
        .flex_wrap()
        .justify_between()
        .items_end()
        .gap(space::S3)
        .child(typeset(text(label), text::LABEL).flex_shrink(1.0).uppercase().text_color(color::muted_foreground))
        .child(view().flex_shrink(1.0).child(readout))
}

/// A value with one decimal and its unit, if any; a dash when there is none.
pub(crate) fn reading(value: f64, unit: &str) -> String {
    if !value.is_finite() { "–".into() } else if unit.is_empty() { format!("{value:.1}") } else { format!("{value:.1} {unit}") }
}

/// The row of `n` evenly placed rows (`banded`: in bands) nearest to `share` of the width, and its center's share.
pub(crate) fn even(n: usize, banded: bool, share: f32) -> Option<(u32, f32)> {
    if n == 0 {
        return None;
    }
    if banded {
        let row = ((share * n as f32) as usize).min(n - 1);
        return Some((row as u32, (row as f32 + 0.5) / n as f32));
    }
    if n == 1 {
        return Some((0, 0.5));
    }
    let row = (share * (n - 1) as f32).round() as usize;
    Some((row as u32, row as f32 / (n - 1) as f32))
}

/// On touch idioms, a layer over a plot: a finger's drag picks the row `nearest` the share of the width under it and moves an accent cross line there; on desktop, nothing (the plot follows the mouse and the keys).
pub(crate) fn scrub(nearest: impl Fn(f32) -> Option<(u32, f32)> + Copy + 'static, report: impl Fn(Option<u32>) + Copy + 'static) -> View {
    let layer = view().absolute().inset(space::S0).test_id("scrub");
    if is_desktop() {
        return layer;
    }
    let width = signal(0.0_f32);
    let x = animated_value(0.0);
    let shown = animated_value(0.0);
    let pick = move |at: f32| {
        let w = width.get_untracked();
        if w <= 0.0 {
            return;
        }
        if let Some((row, center)) = nearest((at / w).clamp(0.0, 1.0)) {
            x.set(center * w);
            shown.set(1.0);
            report(Some(row));
        }
    };
    let leave = move || {
        shown.set(0.0);
        report(None);
    };
    layer
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .claim_touches(TouchClaim::on_start())
        .keep_touches(true)
        .on_responder_grant(move |e: &ResponderEvent| pick(e.location.x.0))
        .on_responder_move(move |e: &ResponderEvent| pick(e.location.x.0))
        .on_responder_release(move |_: &ResponderEvent| leave())
        .on_responder_terminate(move |_: &ResponderEvent| leave())
        .child(view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(stroke::HAIRLINE).bg(color::accent).bind_transform(TransformKind::TranslateX, &x).bind_opacity(&shown))
}

/// A chart of traces: they draw in from the left edge; the cross line snaps to the pointer and the readout above follows it, values in each series' color.
#[component]
pub fn LineChart(props: LineChartProps, cx: Scope<LineChartEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let count = computed(move || props.values.with(Vec::len));
    let at = move |i: usize| {
        let row = hovered.get().map(|r| r as usize);
        props.values.with(|v| v.get(i).and_then(|s| row.map_or(s.last(), |r| s.get(r))).copied().unwrap_or(f64::NAN))
    };
    let readout = dynamic(move || view().flex_row().flex_wrap().gap(space::S3).children((0..count.get()).map(|i| {
        view()
            .flex_row()
            .items_center()
            .gap(space::S1)
            .child(view().size(space::S2).rounded(radius::NONE).bg(move || ink(i)))
            .child(typeset(text(move || props.series.with(|s| s.get(i).cloned().unwrap_or_default())), text::MICRO).uppercase().text_color(color::muted_foreground))
            .child(typeset(text(move || reading(at(i), &props.unit.get())), text::LABEL).text_color(color::foreground))
    })));
    let chart = dynamic(move || {
        let filled = props.variant.get() == LineChartVariant::Area;
        let report = move |row: Option<u32>| {
            hovered.set(row);
            cx.emit(LineChartEvent::Hover(row));
        };
        view().relative().ml(move || props.values.with(|v| axis_room(v.iter().flatten().copied(), 4))).mb(text::MICRO.line_height).child(nsh_base::plot::plot()
            .data(move || props.values.with(|v| rows(v)))
            .accessibility_label(move || Some(props.label.get()))
            .motion(plot_motion())
            .appear_generation(Some(AppearKey::from(0u32)))
            .w_full()
            .h(touch_height(HEIGHT))
            .cross_line_style(|s| s.w(stroke::HAIRLINE).bg(color::accent))
            .dot_style(|s| s.size(space::S2).rounded(radius::NONE).bg(color::card).border(stroke::BORDER).border_color(color::accent))
            .on_hover_change(move |index: &Option<u32>| report(*index))
            .child(nsh_base::plot::grid().ticks(4).stroke_color(color::border).stroke_width(stroke::HAIRLINE))
            .children((0..count.get()).filter(|_| filled).map(|i| nsh_base::plot::area().y1(RowAccessor::key(key(i))).curve(Curve::Linear).fill_color(move || ink(i)).opacity(0.16)))
            .children((0..count.get()).map(|i| nsh_base::plot::line().y(RowAccessor::key(key(i))).curve(Curve::Linear).stroke_color(move || ink(i)).stroke_width(stroke::BORDER)))
            .child(nsh_base::plot::plot_axis().placement(AxisPlacement::Left).ticks(4).label_style(tick_style()).line_style(|s| s.bg(color::foreground)))
            .child(
                nsh_base::plot::plot_axis()
                    .placement(AxisPlacement::Bottom)
                    .format(TickFormat::from_fn(move |_, i| props.ticks.with(|t| t.get(i).cloned().unwrap_or_default())))
                    .label_style(tick_style())
                    .line_style(|s| s.bg(color::foreground)),
            ))
            .child(scrub(move |at| even(props.values.with(|v| v.iter().map(Vec::len).max().unwrap_or(0)), false, at), report))
    });
    view()
        .gap(space::S2)
        .flex_shrink(1.0)
        .min_h(auto())
        .max_w(relative(1.0))
        .child(chart_header(props.label, readout))
        .child(chart)
}
