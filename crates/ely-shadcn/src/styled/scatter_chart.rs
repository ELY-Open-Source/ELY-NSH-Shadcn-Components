//! 0217 ScatterChart: a point per row on two measured axes, a color and a shape per series.

use nsh_base::plot::{AxisPlacement, DotRadius, RadiusScale, Scale};
use nsh_core::{element::StyleRefinement, prelude::*};

use crate::{
    adaptive::touch_height,
    styled::{
        chart_legend::{Mark, hollow, series_color},
        chart_tooltip::{Entry, Reading},
        line_chart::{Bottom, Frame, HEIGHT, Ticks, chart, field, figure, header, places, rows},
    },
    tokens::{color, opacity, radius, space, stroke},
};

/// The look of a [`ScatterChart`]; `scatter` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ScatterChartVariant {
    /// Points of one size.
    #[default]
    Scatter,
    /// Alias 0218 BubbleChart: the area of each point is its third value.
    Bubble,
}

/// The props of [`ScatterChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScatterChartProps {
    /// The title; screen readers name the chart by it.
    pub label: Prop<SharedString>,
    /// The series' names; their order gives them their colors, every other one drawn as rings.
    #[prop(default)]
    pub series: Prop<Vec<SharedString>>,
    /// The points, each `[series, x, y]`, or `[series, x, y, size]` for bubbles; the series by index, below the count of the names or of the points.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// The units of x, of y and of a bubble's size.
    #[prop(default)]
    pub units: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ScatterChartVariant>,
}

/// What a [`ScatterChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScatterChartEvent {
    /// Another point is under the pointer, the arrow keys or a finger: its index in `points`, or `null` when none is.
    #[args(index)]
    Hover(Option<u32>),
}

/// A point: its place in `points`, its series and its x, y and size.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Spot {
    index: usize,
    series: usize,
    at: [f64; 3],
}

/// The points that have a series, one of `named` or fewer than there are points, an x and a y, from left to right, the order the arrow keys go through them.
fn spots(points: &[Vec<f64>], named: usize) -> Vec<Spot> {
    let known = 0.0..named.max(points.len()) as f64;
    let spot = |(index, p): (usize, &Vec<f64>)| match p[..] {
        [series, x, y, ..] if known.contains(&series) && x.is_finite() && y.is_finite() => Some(Spot { index, series: series as usize, at: [x, y, p.get(3).copied().unwrap_or(f64::NAN)] }),
        _ => None,
    };
    let mut all: Vec<Spot> = points.iter().enumerate().filter_map(spot).collect();
    all.sort_by(|a, b| a.at[0].total_cmp(&b.at[0]));
    all
}

/// The radii of the smallest and the largest bubble.
const BUBBLE: [Points; 2] = [space::S1, space::S5];

/// Points that pop in once and then follow their data; the one under the pointer, the arrow keys or a finger stands out and reads its values.
#[component]
pub fn ScatterChart(props: ScatterChartProps, cx: Scope<ScatterChartEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let bubble = move || props.variant.get() == ScatterChartVariant::Bubble;
    let spots = computed(move || props.points.with(|p| spots(p, props.series.with(Vec::len))));
    let count = computed(move || spots.with(Vec::len));
    let groups = computed(move || spots.with(|s| s.iter().map(|s| s.series + 1).max().unwrap_or(0)).max(props.series.with(Vec::len)));
    let unit = move |axis: usize| props.units.with(|u| u.get(axis).cloned().unwrap_or_default());
    let along = move |axis: usize| spots.with(|s| s.iter().map(|s| s.at[axis]).collect::<Vec<_>>());
    let axis = move |of: usize| computed(move || Ticks::around(along(of).into_iter()).in_unit(&unit(of)));
    let (across, up) = (axis(0), axis(1));
    let digits = computed(move || [0, 1, 2].map(|of| places(along(of).into_iter())));
    let name = move |s: usize| props.series.with(|n| n.get(s).cloned().unwrap_or_default());
    let reading = computed(move || {
        let spot = hovered.get().and_then(|row| spots.with(|s| s.get(row as usize).copied()))?;
        let axes = if bubble() { 0..3 } else { 0..2 };
        let values: Vec<String> = axes.map(|of| figure(spot.at[of], digits.get()[of], &unit(of)).to_string()).collect();
        Some(Reading { title: SharedString::default(), entries: vec![Entry { mark: Some((spot.series, Mark::Point)), name: name(spot.series), value: values.join(" · ").into() }] })
    });
    let legend = move || (0..groups.get()).map(|s| Entry { mark: Some((s, Mark::Point)), name: name(s), value: SharedString::default() }).collect();
    let report = move |row: Option<u32>| {
        hovered.set(row);
        cx.emit(ScatterChartEvent::Hover(row.and_then(|r| spots.with_untracked(|s| s.get(r as usize).map(|s| s.index as u32)))));
    };
    let nearest = move |share: f32| {
        let [lo, hi] = across.with_untracked(Ticks::domain)?;
        let place = |spot: &Spot| ((spot.at[0] - lo) / (hi - lo)) as f32;
        spots.with_untracked(|s| s.iter().map(place).enumerate().min_by(|a, b| (a.1 - share).abs().total_cmp(&(b.1 - share).abs())).map(|(row, at)| (row as u32, at)))
    };
    let dots = move |s: usize| {
        let ring = hollow(s);
        nsh_base::plot::dot()
            .value(field(s))
            .r(move || if bubble() { DotRadius::Row(field(groups.get() + 1)) } else { DotRadius::Points(space::S1) })
            .r_scale(move || bubble().then(|| RadiusScale::new(BUBBLE[0], BUBBLE[1])))
            .inactive_opacity(Some(Percentage(opacity::DISABLED)))
            .hover_dot_style(|s: StyleRefinement| s.rounded(radius::FULL).outline(stroke::LINE).outline_color(color::background))
            .fill_color(move || match (ring, bubble()) {
                (true, _) => color::background().opacity(opacity::DISABLED),
                (false, true) => series_color(s).opacity(opacity::DISABLED),
                (false, false) => series_color(s),
            })
            .stroke_color(move || series_color(s))
            .stroke_width(if ring { stroke::LINE } else { stroke::BORDER })
    };
    let columns = move || {
        spots.with(|all| {
            let value = |s: usize| all.iter().map(|spot| if spot.series == s { spot.at[1] } else { f64::NAN }).collect::<Vec<_>>();
            let mut columns: Vec<Vec<f64>> = (0..groups.get()).map(value).collect();
            columns.extend([0, 2].map(|of| all.iter().map(|spot| spot.at[of]).collect()));
            columns
        })
    };
    let frame = Frame { label: props.label, height: touch_height(HEIGHT), values: (AxisPlacement::Left, up), bottom: Bottom::Values(across), count, reading };
    let plot = frame.plot(
        move |plot| {
            plot.data(move || rows(&columns()))
                .x(move || Some(field(groups.get())))
                .x_scale(move || Some(Scale::Linear { domain: across.with(Ticks::domain), reverse: false }))
                .child(each(move || (0..groups.get()).collect::<Vec<_>>(), |s| *s, move |s, _| dots(s.get_untracked())))
        },
        nearest,
        report,
    );
    chart(header(props.label, legend), plot)
}
