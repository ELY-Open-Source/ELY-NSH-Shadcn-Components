//! 0213 BarChart: square-cut bars grown from the baseline one after another, the rest dimmed under the cross line (reference image 10 TANKLEVEL columns, image 8 grid).

use nsh_base::plot::{AppearKey, AxisPlacement, BandScale, Scale, TickFormat};
use nsh_core::{element::RowAccessor, prelude::*};

use crate::{
    adaptive::touch_height,
    styled::{
        line_chart::{HEIGHT, axis_room, chart_header, even, ink, key, plot_motion, reading, rows, scrub, tick_style},
        text::typeset,
    },
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`BarChart`]; `grouped` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BarChartVariant {
    /// The series side by side in each category.
    #[default]
    Grouped,
    /// Alias 0214 StackedBarChart: the series stacked in each category.
    Stacked,
    /// Alias 0222 Histogram: the first series' samples counted into touching bins.
    Histogram,
}

/// The props of [`BarChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BarChartProps {
    /// The caption; screen readers name the chart by it.
    pub label: Prop<SharedString>,
    /// The series names.
    #[prop(default)]
    pub series: Prop<Vec<SharedString>>,
    /// Each series' values, one per category; a histogram's samples.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The category names along the bottom axis.
    #[prop(default)]
    pub categories: Prop<Vec<SharedString>>,
    /// The unit after each value; a histogram's sample unit.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BarChartVariant>,
}

/// What a [`BarChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BarChartEvent {
    /// The cross line moved to another category; `null` once the pointer leaves.
    #[args(index)]
    Hover(Option<u32>),
}

/// A histogram's bins.
const BINS: usize = 8;

/// `samples` counted into [`BINS`] equal bins: the counts, the first edge and the bin width.
fn bins(samples: &[f64]) -> (Vec<f64>, f64, f64) {
    let (lo, hi) = samples.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
    if samples.is_empty() {
        return (Vec::new(), 0.0, 0.0);
    }
    let width = ((hi - lo) / BINS as f64).max(f64::EPSILON);
    let mut counts = vec![0.0; BINS];
    for v in samples {
        counts[(((v - lo) / width) as usize).min(BINS - 1)] += 1.0;
    }
    (counts, lo, width)
}

/// Bars per category: they grow in staggered; under the cross line the others dim and the readout lists the category's values.
#[component]
pub fn BarChart(props: BarChartProps, cx: Scope<BarChartEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let histogram = move || props.variant.get() == BarChartVariant::Histogram;
    let shown = computed(move || props.values.with(|v| if histogram() { vec![bins(v.first().map_or(&[][..], |s| s)).0] } else { v.clone() }));
    let edges = computed(move || props.values.with(|v| v.first().map(|s| bins(s)).map_or((0.0, 0.0), |(_, lo, w)| (lo, w))));
    let category = move |i: usize| -> SharedString {
        if histogram() {
            let (lo, w) = edges.get();
            return format!("{:.0}–{:.0}", lo + w * i as f64, lo + w * (i + 1) as f64).into();
        }
        props.categories.with(|c| c.get(i).cloned().unwrap_or_default())
    };
    let count = computed(move || shown.with(Vec::len));
    let width = computed(move || shown.with(|v| v.iter().map(Vec::len).max().unwrap_or(0)));
    let readout = dynamic(move || {
        let row = hovered.get().map(|r| r as usize);
        view()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(space::S3)
            .children(row.map(|r| typeset(text(category(r)), text::LABEL).uppercase().text_color(color::foreground)))
            .children((0..count.get()).map(|i| {
                let value = move || shown.with(|v| v.get(i).and_then(|s| row.map_or(s.last(), |r| s.get(r))).copied().unwrap_or(f64::NAN));
                let unit = move || if histogram() { String::new() } else { props.unit.get().to_string() };
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S1)
                    .child(view().size(space::S2).rounded(radius::NONE).bg(move || ink(i)))
                    .child(typeset(text(move || if histogram() { props.unit.get() } else { props.series.with(|s| s.get(i).cloned().unwrap_or_default()) }), text::MICRO).uppercase().text_color(color::muted_foreground))
                    .child(typeset(text(move || if histogram() && value().is_finite() { format!("{:.0}", value()) } else { reading(value(), &unit()) }), text::LABEL).text_color(color::foreground))
            }))
    });
    let chart = dynamic(move || {
        let variant = props.variant.get();
        let mut band = BandScale::default();
        band.padding_inner = Percentage(if variant == BarChartVariant::Histogram { 0.04 } else { 0.24 });
        band.padding_outer = Percentage(0.12);
        band.group_padding = Percentage(0.08);
        let report = move |row: Option<u32>| {
            hovered.set(row);
            cx.emit(BarChartEvent::Hover(row));
        };
        let stacked = variant == BarChartVariant::Stacked;
        let totals = move |v: &Vec<Vec<f64>>, up: bool| (0..width.get()).map(move |c| v.iter().filter_map(|s| s.get(c).copied()).filter(|x| (*x > 0.0) == up).sum::<f64>()).filter(move |_| stacked).collect::<Vec<_>>();
        view()
            .relative()
            .ml(move || shown.with(|v| axis_room(v.iter().flatten().copied().chain(totals(v, true)).chain(totals(v, false)), 4)))
            .mb(text::MICRO.line_height)
            .child(
                nsh_base::plot::plot()
                    .data(move || shown.with(|v| rows(v)))
                    .x_scale(Some(Scale::Band(band)))
                    .accessibility_label(move || Some(props.label.get()))
                    .motion(plot_motion())
                    .appear_generation(Some(AppearKey::from(0u32)))
                    .w_full()
                    .h(touch_height(HEIGHT))
                    .cross_line_style(|s| s.w(stroke::HAIRLINE).bg(color::accent))
                    .on_hover_change(move |index: &Option<u32>| report(*index))
                    .child(nsh_base::plot::grid().ticks(4).stroke_color(color::border).stroke_width(stroke::HAIRLINE))
                    .children((0..count.get()).map(move |i| {
                        let mark = nsh_base::plot::bar().value(RowAccessor::key(key(i))).stagger(Percentage(0.5)).inactive_opacity(Some(Percentage(0.32))).fill_color(move || ink(i));
                        if variant == BarChartVariant::Stacked { mark.stack(Some(SharedString::from("all"))) } else { mark }
                    }))
                    .child(nsh_base::plot::plot_axis().placement(AxisPlacement::Left).ticks(4).label_style(tick_style()).line_style(|s| s.bg(color::foreground)))
                    .child(nsh_base::plot::plot_axis().placement(AxisPlacement::Bottom).format(TickFormat::from_fn(move |_, i| category(i))).label_style(tick_style()).line_style(|s| s.bg(color::foreground))),
            )
            .child(scrub(move |at| even(width.get_untracked(), true, at), report))
    });
    view()
        .gap(space::S2)
        .flex_shrink(1.0)
        .min_h(auto())
        .max_w(relative(1.0))
        .child(chart_header(props.label, readout))
        .child(chart)
}
