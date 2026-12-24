//! 0213 BarChart: a value per category as bars, the series side by side or stacked, or samples counted into a histogram.

use nsh_base::plot::{AxisPlacement, BandScale, BarCornerRadii, Scale};
use nsh_core::prelude::*;

use crate::{
    adaptive::touch_height,
    styled::{
        chart_legend::{Mark, series_color},
        chart_tooltip::{Entry, Reading},
        line_chart::{Bottom, Frame, HEIGHT, ROUNDING, Ticks, chart, extent, field, figure, header, in_order, longest, nearest_band, number, places, round_step, rows, shown},
        look::says,
    },
    tokens::{opacity, radius, space, stroke},
};

/// The look of a [`BarChart`]; `grouped` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BarChartVariant {
    /// The series side by side in each category.
    #[default]
    Grouped,
    /// Alias 0214 StackedBarChart: the series on top of each other in each category.
    Stacked,
    /// Alias 0222 Histogram: the samples of the first series counted into ranges.
    Histogram,
}

/// The props of [`BarChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BarChartProps {
    /// The title; screen readers name the chart by it.
    pub label: Prop<SharedString>,
    /// The series' names; their order gives them their colors. A histogram takes what it counts, such as `builds`, and writes it after each count.
    #[prop(default)]
    pub series: Prop<Vec<SharedString>>,
    /// Each series' values, one per category; a series without values is hidden and keeps its color. A histogram takes its samples.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The categories' names under the chart; where they would run together, every few are shown.
    #[prop(default)]
    pub categories: Prop<Vec<SharedString>>,
    /// The unit after each value, or of a histogram's samples.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BarChartVariant>,
}

/// What a [`BarChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BarChartEvent {
    /// The pointer, an arrow key or a finger moved to another category: its index, or `null` once it left.
    #[args(index)]
    Hover(Option<u32>),
}

/// The most ranges a histogram counts its samples into, but for one at an uneven end.
const BINS: f64 = 10.0;

/// Samples counted into ranges of a round width.
#[derive(Debug, Clone, PartialEq, Default)]
struct Bins {
    first: f64,
    width: f64,
    counts: Vec<f64>,
}

impl Bins {
    /// `samples` counted; the greatest one belongs to the last range.
    fn of(samples: &[f64]) -> Self {
        let samples = || samples.iter().copied().filter(|v| v.is_finite());
        let Some((lo, hi)) = extent(samples()) else { return Self::default() };
        let width = if hi > lo { round_step((hi - lo) / BINS, |_| true) } else { 1.0 };
        let first = (lo / width + ROUNDING).floor() * width;
        let mut counts = vec![0.0; (((hi - first) / width - ROUNDING).ceil() as usize).max(1)];
        let last = counts.len() - 1;
        for sample in samples() {
            counts[(((sample - first) / width + ROUNDING) as usize).min(last)] += 1.0;
        }
        Self { first, width, counts }
    }

    /// The names of the ranges, each from its first value to the next one's.
    fn names(&self) -> Vec<SharedString> {
        let digits = places([self.first, self.width].into_iter());
        let edge = |i: usize| self.first + self.width * i as f64;
        let dash = if self.first < 0.0 { " – " } else { "–" };
        (0..self.counts.len()).map(|i| format!("{}{dash}{}", number(edge(i), digits), number(edge(i + 1), digits)).into()).collect()
    }
}

/// The series of `values` as a stack draws them: each bar but a row's last cut short by `gap`, then what was cut from each, so that every row adds up as before.
fn cut(values: &[Vec<f64>], gap: f64) -> Vec<Vec<f64>> {
    let (mut bars, mut gaps) = (values.to_vec(), values.to_vec());
    for row in 0..longest(values) {
        let any = |i: usize| values[i].get(row).is_some_and(|v| v.is_finite() && *v != 0.0);
        let last = (0..values.len()).rev().find(|i| any(*i));
        for i in (0..values.len()).filter(|i| row < values[*i].len()) {
            let value = values[i][row];
            gaps[i][row] = if Some(i) == last || !value.is_finite() { 0.0 } else { value.abs().min(gap).copysign(value) };
            bars[i][row] = value - gaps[i][row];
        }
    }
    bars.append(&mut gaps);
    bars
}

/// What each row of `values` adds up to, above and below zero.
fn totals(values: &[Vec<f64>]) -> impl Iterator<Item = f64> {
    let side = |row: usize, sign: f64| values.iter().filter_map(|v| v.get(row)).filter(|v| **v * sign > 0.0).sum::<f64>();
    (0..longest(values)).flat_map(move |row| [side(row, 1.0), side(row, -1.0)])
}

/// The bands of the categories: how much of a band stands between neighbors, and the widest one.
fn band(variant: BarChartVariant) -> BandScale {
    let (between, widest) = match variant {
        BarChartVariant::Grouped => (0.3, Some(space::S16)),
        BarChartVariant::Stacked => (0.4, Some(space::S10)),
        BarChartVariant::Histogram => (0.04, None),
    };
    let mut band = BandScale::default();
    band.padding_inner = Percentage(between);
    band.padding_outer = Percentage(between / 2.0);
    band.group_padding = Percentage(0.08);
    band.max_band_width = widest;
    band
}

/// Bars that grow in once and then follow their data; at the category under the pointer, the arrow keys or a finger the others step back.
#[component]
pub fn BarChart(props: BarChartProps, cx: Scope<BarChartEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let variant = props.variant;
    let histogram = move || variant.get() == BarChartVariant::Histogram;
    let stacked = move || variant.get() == BarChartVariant::Stacked;
    let bins = computed(move || if histogram() { props.values.with(|v| v.first().map(|s| Bins::of(s))).unwrap_or_default() } else { Bins::default() });
    let values = computed(move || if histogram() { vec![bins.with(|b| b.counts.clone())] } else { props.values.get() });
    let names = computed(move || if histogram() { bins.with(Bins::names) } else { props.categories.get() });
    let series = move |i: usize| props.series.with(|s| s.get(i).cloned().unwrap_or_default());
    let count = computed(move || values.with(|v| longest(v)));
    let digits = computed(move || values.with(|v| places(v.iter().flatten().copied())));
    let ticks = computed(move || {
        values.with(|v| {
            let ends: Vec<f64> = if stacked() { totals(v).collect() } else { v.iter().flatten().copied().collect() };
            Ticks::around(ends.into_iter().chain((longest(v) > 0).then_some(0.0)))
        })
    });
    let entries = move |at: Option<usize>| -> Vec<Entry> {
        let total = |v: &Vec<f64>| v.iter().copied().filter(|v| v.is_finite()).sum::<f64>();
        let value = |i: usize| values.with(|v| at.map_or_else(|| total(&v[i]), |row| v[i].get(row).copied().unwrap_or(f64::NAN)));
        let entry = |i: usize| {
            let (name, unit) = if histogram() { (SharedString::default(), series(i)) } else { (series(i), props.unit.get()) };
            Entry { mark: Some((i, Mark::Swatch)), name, value: figure(value(i), digits.get(), &unit) }
        };
        values.with(|v| shown(v)).into_iter().map(entry).collect()
    };
    let title = move |row: usize| {
        let name = names.with(|n| n.get(row).cloned().unwrap_or_default());
        if histogram() && props.unit.with(|u| says(u)) { format!("{name} {}", props.unit.get()).into() } else { name }
    };
    let reading = computed(move || {
        let row = hovered.get().map(|r| r as usize).filter(|r| *r < count.get())?;
        Some(Reading { title: title(row), entries: entries(Some(row)) })
    });
    let corners = move |i: usize| {
        let (tip, below) = (radius::SM, values.with(|v| v.iter().flatten().any(|v| *v < 0.0)));
        let top = !stacked() || values.with(|v| shown(v)).last() == Some(&i);
        match (top, below) {
            (false, _) => BarCornerRadii::default(),
            (true, true) => BarCornerRadii::all(tip),
            (true, false) => BarCornerRadii::from(Corners { top_left: tip, top_right: tip, ..Corners::default() }),
        }
    };
    let bars = move |i: usize, stacked: bool| {
        let pile = stacked.then(|| SharedString::from("all"));
        let bar = nsh_base::plot::bar()
            .value(field(i))
            .stack(pile.clone())
            .corner_radii(move || corners(i))
            .inactive_opacity(Some(Percentage(opacity::DISABLED)))
            .fill_color(move || series_color(i));
        let gap = stacked.then(|| nsh_base::plot::bar().value(move || Some(field(values.with(Vec::len) + i))).stack(pile).fill_color(AdaptiveColor::TRANSPARENT));
        std::iter::once(bar).chain(gap)
    };
    let set = computed(move || (stacked(), values.with(|v| shown(v))));
    let marks = in_order(move || set.get(), move |(stacked, series)| series.iter().flat_map(|i| bars(*i, *stacked)).collect());
    let frame = Frame { label: props.label, height: touch_height(HEIGHT), values: (AxisPlacement::Left, ticks), bottom: Bottom::Bands(names), count, reading };
    let report = move |row: Option<u32>| {
        hovered.set(row);
        cx.emit(BarChartEvent::Hover(row));
    };
    let plot = frame.plot(
        move |plot| {
            plot.data(move || values.with(|v| if stacked() { rows(&cut(v, ticks.with(|t| t.span(stroke::LINE)))) } else { rows(v) }))
                .x_scale(move || Some(Scale::Band(band(variant.get()))))
                .child(marks)
        },
        move |share| nearest_band(count.get_untracked(), share),
        report,
    );
    chart(header(props.label, move || entries(None)), plot)
}
