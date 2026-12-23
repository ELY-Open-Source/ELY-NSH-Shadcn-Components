//! 0223 BoxPlot: how the samples of each group spread, a box from quartile to quartile, its median, whiskers and outliers.

use nsh_base::plot::{AxisPlacement, BandScale, BarBase, BarCornerRadii, Scale};
use nsh_core::{element::StyleRefinement, prelude::*};

use crate::{
    adaptive::touch_height,
    styled::{
        chart_legend::WASH,
        chart_tooltip::{Entry, Reading},
        line_chart::{Bottom, Frame, HEIGHT, Ticks, chart, field, figure, header, nearest_band, places, rows},
    },
    tokens::{color, opacity, radius, space, stroke},
};

/// The look of a [`BoxPlot`]; `box` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BoxPlotVariant {
    /// A box over the middle half of the samples, rings for outliers.
    #[default]
    Box,
    /// The samples themselves as points, and the median.
    Points,
}

/// The props of [`BoxPlot`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BoxPlotProps {
    /// The title; screen readers name the chart by it.
    pub label: Prop<SharedString>,
    /// The groups' names under the chart.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// Each group's samples, in any order.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The unit after each value.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// What the card calls the five numbers of a group: low whisker, lower quartile, median, upper quartile, high whisker.
    #[prop(default)]
    pub stats: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BoxPlotVariant>,
}

/// What a [`BoxPlot`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BoxPlotEvent {
    /// The pointer, an arrow key or a finger moved to another group: its index, or `null` once it left.
    #[args(index)]
    Hover(Option<u32>),
}

/// How far a whisker reaches past its quartile at most, in heights of the box (Tukey).
const FENCE: f64 = 1.5;

/// The most samples of a group drawn as points; of more, every few are.
const POINTS: usize = 48;

/// A group's samples in order and what they come to.
#[derive(Debug, Clone, PartialEq)]
struct Group {
    sorted: Vec<f64>,
    /// Low whisker, lower quartile, median, upper quartile, high whisker; not numbers without a sample.
    stats: [f64; 5],
}

impl Group {
    fn of(samples: &[f64]) -> Self {
        let mut sorted: Vec<f64> = samples.iter().copied().filter(|v| v.is_finite()).collect();
        sorted.sort_by(f64::total_cmp);
        let Some(last) = sorted.len().checked_sub(1) else { return Self { sorted, stats: [f64::NAN; 5] } };
        let quantile = |share: f64| {
            let at = share * last as f64;
            let (lo, hi) = (sorted[at.floor() as usize], sorted[at.ceil() as usize]);
            lo + (hi - lo) * at.fract()
        };
        let [lower, median, upper] = [0.25, 0.5, 0.75].map(quantile);
        let reach = (upper - lower) * FENCE;
        let low = sorted.iter().copied().find(|v| *v >= lower - reach).unwrap_or(lower);
        let high = sorted.iter().copied().rfind(|v| *v <= upper + reach).unwrap_or(upper);
        Self { stats: [low.min(lower), lower, median, upper, high.max(upper)], sorted }
    }

    /// The samples past the whiskers.
    fn outliers(&self) -> Vec<f64> {
        self.sorted.iter().copied().filter(|v| *v < self.stats[0] || *v > self.stats[4]).collect()
    }

    /// The samples, thinned evenly to [`POINTS`].
    fn points(&self) -> Vec<f64> {
        self.sorted.iter().copied().step_by(self.sorted.len().div_ceil(POINTS).max(1)).collect()
    }
}

/// The columns before the points': the five numbers, then the lengths of the box under its median, of the median's line and of the box over it.
const COLUMNS: usize = 8;

/// The columns of the plot: [`COLUMNS`], then one per point of the group with the most, `line` the thickness of a median.
fn columns(groups: &[Group], points: bool, line: f64) -> Vec<Vec<f64>> {
    let dots: Vec<Vec<f64>> = groups.iter().map(|g| if points { g.points() } else { g.outliers() }).collect();
    let most = dots.iter().map(Vec::len).max().unwrap_or(0);
    let fixed = |column: usize| {
        let cell = move |g: &Group| {
            let [_, lower, median, upper, _] = g.stats;
            let under = (median - line / 2.0 - lower).max(0.0);
            match column {
                5 => under,
                6 => line,
                7 => (upper - lower - under - line).max(0.0),
                stat => g.stats[stat],
            }
        };
        groups.iter().map(cell).collect::<Vec<_>>()
    };
    let point = |at: usize| dots.iter().map(|d| d.get(at).copied().unwrap_or(f64::NAN)).collect();
    (0..COLUMNS).map(fixed).chain((0..most).map(point)).collect()
}

/// Boxes that grow in once and then follow their samples; the group under the pointer, the arrow keys or a finger reads its five numbers.
#[component]
pub fn BoxPlot(props: BoxPlotProps, cx: Scope<BoxPlotEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let points = move || props.variant.get() == BoxPlotVariant::Points;
    let groups = computed(move || props.values.with(|v| v.iter().map(|s| Group::of(s)).collect::<Vec<_>>()));
    let names = computed(move || props.groups.get());
    let count = computed(move || groups.with(Vec::len));
    let digits = computed(move || groups.with(|g| places(g.iter().flat_map(|g| g.stats))));
    let ticks = computed(move || groups.with(|g| Ticks::around(g.iter().flat_map(|g| g.sorted.iter().copied()))));
    let table = computed(move || groups.with(|g| columns(g, points(), ticks.with(|t| t.span(stroke::LINE)))));
    let reading = computed(move || {
        let row = hovered.get().map(|r| r as usize)?;
        let stats = groups.with(|g| g.get(row).map(|g| g.stats))?;
        let name = |i: usize| props.stats.with(|s| s.get(i).cloned().unwrap_or_default());
        let entry = |i: usize| Entry { mark: None, name: name(i), value: figure(stats[i], digits.get(), &props.unit.get()) };
        Some(Reading { title: names.with(|n| n.get(row).cloned().unwrap_or_default()), entries: (0..stats.len()).rev().map(entry).collect() })
    });
    let faded = Some(Percentage(opacity::DISABLED));
    let whisker = move |from: usize, to: usize| nsh_base::plot::rule().value(field(to)).base(BarBase::Row(field(from))).inactive_opacity(faded).stroke_color(color::chart_1).stroke_width(stroke::BORDER);
    let part = move |of: usize, corners: BarCornerRadii, strength: f32| {
        nsh_base::plot::bar()
            .value(field(of))
            .base(BarBase::Row(field(1)))
            .stack(Some(SharedString::from("box")))
            .corner_radii(corners)
            .inactive_opacity(faded)
            .fill_color(move || if strength < 1.0 && points() { AdaptiveColor::TRANSPARENT } else { color::chart_1().opacity(strength) })
    };
    let corner = space::S0_5;
    let (foot, head) = (Corners { bottom_left: corner, bottom_right: corner, ..Corners::default() }, Corners { top_left: corner, top_right: corner, ..Corners::default() });
    // A plot with a `dot()` mark follows the pointer from dot to dot; the dots of a line without a stroke leave it to the groups.
    let dot = move |at: usize| {
        let style = move |s: StyleRefinement| {
            let s = s.size(space::S1_5).rounded(radius::FULL).border(stroke::BORDER).border_color(move || if points() { AdaptiveColor::TRANSPARENT } else { color::chart_1() });
            s.bg(move || if points() { color::chart_1().opacity(opacity::DISABLED) } else { color::background() })
        };
        nsh_base::plot::line().y(field(COLUMNS + at)).stroke_none().dot(true).dot_style(style)
    };
    let mut band = BandScale::default();
    band.padding_inner = Percentage(0.5);
    band.padding_outer = Percentage(0.25);
    band.max_band_width = Some(space::S12);
    let frame = Frame { label: props.label, height: touch_height(HEIGHT), values: (AxisPlacement::Left, ticks), bottom: Bottom::Bands(names), count, reading };
    let report = move |row: Option<u32>| {
        hovered.set(row);
        cx.emit(BoxPlotEvent::Hover(row));
    };
    let plot = frame.plot(
        move |plot| {
            plot.data(move || table.with(|t| rows(t)))
                .y(Some(field(2)))
                .x_scale(Some(Scale::Band(band)))
                .child(whisker(0, 1))
                .child(whisker(3, 4))
                .child(when(points, move || whisker(1, 3)))
                .child(part(5, foot.into(), WASH))
                .child(part(6, BarCornerRadii::default(), 1.0))
                .child(part(7, head.into(), WASH))
                .child(each(move || (0..table.with(Vec::len).saturating_sub(COLUMNS)).collect::<Vec<_>>(), |at| *at, move |at, _| dot(at.get_untracked())))
        },
        move |share| nearest_band(count.get_untracked(), share),
        report,
    );
    chart(header(props.label, Vec::new), plot)
}
