//! 0211 LineChart: values over time as lines on a quiet grid, each series' latest value beside the title.

use std::iter::once;

use nsh_base::plot::{AppearKey, AxisPlacement, Curve, PlotAccessibilityValue, PlotElement, PlotMotion, Scale, TickFormat, TooltipPlacement};
use nsh_core::{
    PanActivation, TransformKind,
    element::{RowAccessor, Rows, Style, StyleRefinement, Timing, TouchClaim},
    prelude::*,
};

use crate::{
    adaptive::touch_height,
    styled::{
        chart_legend::{Mark, WASH, dashed, key, series_color},
        chart_tooltip::{Entry, Reading, STRONG, card, float},
        look::ringed,
        text::{measure, typeset},
    },
    tokens::{color, motion, opacity, radius, space, stroke, text},
};

/// The look of a [`LineChart`]; `line` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LineChartVariant {
    /// A line per series.
    #[default]
    Line,
    /// Alias 0212 AreaChart: each line over a wash of its color, down to the baseline.
    Area,
}

/// The props of [`LineChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LineChartProps {
    /// The title; screen readers name the chart by it.
    pub label: Prop<SharedString>,
    /// The series' names; their order gives them their colors and dashes.
    #[prop(default)]
    pub series: Prop<Vec<SharedString>>,
    /// Each series' values, one per row; a series without values is hidden and keeps its color.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The rows' names under the chart, such as times; where they would run together, every few are shown.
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
    /// The pointer, an arrow key or a finger moved to another row: its index, or `null` once it left.
    #[args(index)]
    Hover(Option<u32>),
}

/// The height of the charts' plots.
pub(crate) const HEIGHT: Points = Points(space::S16.0 * 3.0);

/// The field of series `i` in [`rows`].
pub(crate) fn field(i: usize) -> RowAccessor {
    RowAccessor::key(format!("s{i}"))
}

/// One row per value, one field per series.
pub(crate) fn rows(values: &[Vec<f64>]) -> Rows {
    Rows::from_columns(longest(values), values.iter().enumerate().map(|(i, v)| (format!("s{i}").into(), v.clone())))
}

/// The rows of the longest of `values`.
pub(crate) fn longest(values: &[Vec<f64>]) -> usize {
    values.iter().map(Vec::len).max().unwrap_or(0)
}

/// Marks draw in once over `EMPHASIS` and follow the data over `SLOW`; the keys glide from row to row.
pub(crate) fn plot_motion() -> PlotMotion {
    PlotMotion {
        appear: Some(Timing::new(motion::EMPHASIS, motion::OUT)),
        update: Some(Timing::new(motion::SLOW, motion::OUT)),
        enter: Some(Timing::new(motion::FAST, motion::OUT)),
        exit: Some(Timing::new(motion::FAST, motion::IN)),
        pointer: Some(motion::SNAP),
    }
}

/// The most decimals a value is written with.
const DIGITS: usize = 6;

/// The decimals it takes to write every one of `values`, so that a column of them lines up.
pub(crate) fn places(values: impl Iterator<Item = f64>) -> usize {
    let decimals = |v: f64| format!("{v:.DIGITS$}").trim_end_matches('0').split_once('.').map_or(0, |(_, d)| d.len());
    values.filter(|v| v.is_finite()).map(decimals).max().unwrap_or(0)
}

/// `value` with `digits` decimals, thousands grouped, a minus sign before what is below zero.
pub(crate) fn number(value: f64, digits: usize) -> String {
    let fixed = format!("{:.digits$}", value.abs());
    let (whole, rest) = fixed.split_at(fixed.find('.').unwrap_or(fixed.len()));
    let below = value < 0.0 && fixed.contains(|c: char| ('1'..='9').contains(&c));
    let mut out = String::from(if below { "−" } else { "" });
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out + rest
}

/// `unit` as it follows a number: `%` and `°` touch it, others stand a space off.
fn suffix(unit: &str) -> String {
    if unit.is_empty() || unit.starts_with(['%', '°']) { unit.to_string() } else { format!(" {unit}") }
}

/// `value` with `digits` decimals and its unit; a dash where there is none.
pub(crate) fn figure(value: f64, digits: usize, unit: &str) -> SharedString {
    if value.is_finite() { format!("{}{}", number(value, digits), suffix(unit)).into() } else { "–".into() }
}

/// [`figure`] of how far something moved, with its sign.
pub(crate) fn change(by: f64, digits: usize, unit: &str) -> SharedString {
    if by > 0.0 && by.is_finite() { format!("+{}", figure(by, digits, unit)).into() } else { figure(by, digits, unit) }
}

/// The most steps a value axis takes.
const STEPS: f64 = 5.0;

/// The round steps of a power of ten.
const ROUND: [f64; 5] = [1.0, 2.0, 2.5, 5.0, 10.0];

/// Makes up for the rounding of a value over a whole number of steps.
pub(crate) const ROUNDING: f64 = 1e-9;

/// The largest value an axis writes in full; past it, thousands become `10K`.
const FULL: f64 = 10_000.0;

/// The first round step from `least` up that `fits`, or the last one tried.
pub(crate) fn round_step(least: f64, fits: impl Fn(f64) -> bool) -> f64 {
    let power = 10f64.powf(least.log10().floor());
    let steps = [power, power * 10.0].into_iter().flat_map(|power| ROUND.map(|s| s * power)).filter(|s| *s >= least * (1.0 - ROUNDING));
    steps.clone().find(|s| fits(*s)).or(steps.last()).unwrap_or(least)
}

/// The least and the greatest of `values`; `None` without a finite one.
pub(crate) fn extent(values: impl Iterator<Item = f64>) -> Option<(f64, f64)> {
    values.filter(|v| v.is_finite()).fold(None, |held, v| Some(held.map_or((v, v), |(lo, hi): (f64, f64)| (lo.min(v), hi.max(v)))))
}

/// The round values along an axis and how they are written.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Ticks {
    values: Vec<f64>,
    digits: usize,
    /// What the texts count in, and its letter.
    scale: (f64, &'static str),
    unit: String,
}

impl Ticks {
    /// Up to [`STEPS`] round steps that hold every one of `values`; none without a value.
    pub(crate) fn around(values: impl Iterator<Item = f64>) -> Self {
        let Some((lo, hi)) = extent(values) else { return Self::default() };
        let room = if hi > lo { 0.0 } else if lo == 0.0 { 1.0 } else { lo.abs() / STEPS };
        let (lo, hi) = (lo - room, hi + room);
        let ends = |step: f64| ((lo / step + ROUNDING).floor(), (hi / step - ROUNDING).ceil());
        let step = round_step((hi - lo) / STEPS, |step| ends(step).1 - ends(step).0 <= STEPS);
        let (first, last) = ends(step);
        let most = first.abs().max(last.abs()) * step;
        let scale = [(1e9, "B"), (1e6, "M"), (1e3, "K")].into_iter().find(|(size, _)| most >= f64::max(*size, FULL)).unwrap_or((1.0, ""));
        Self { values: (0..=(last - first) as usize).map(|i| (first + i as f64) * step).collect(), digits: places(once(step / scale.0)), scale, unit: String::new() }
    }

    /// The same ticks with `unit` after each number.
    pub(crate) fn in_unit(self, unit: &str) -> Self {
        Self { unit: suffix(unit), ..self }
    }

    /// The values, from the least to the greatest.
    pub(crate) fn values(&self) -> &[f64] {
        &self.values
    }

    /// The values between which the axis runs.
    pub(crate) fn domain(&self) -> Option<[f64; 2]> {
        Some([*self.values.first()?, *self.values.last()?])
    }

    /// How much of the axis `points` of a plot take.
    pub(crate) fn span(&self, points: Points) -> f64 {
        self.domain().map_or(0.0, |[lo, hi]| (hi - lo) * f64::from(points.0 / HEIGHT.0))
    }

    /// The text of the tick at `value`.
    fn text(&self, value: f64) -> SharedString {
        let (size, letter) = self.scale;
        if value == 0.0 { format!("0{}", self.unit).into() } else { format!("{}{letter}{}", number(value / size, self.digits), self.unit).into() }
    }

    /// The room the texts take beside a plot.
    fn room(&self) -> Points {
        px(self.values.iter().map(|v| measure(&self.text(*v), text::CAPTION)).fold(0.0, f32::max)) + space::S2
    }
}

/// The type of the texts along an axis.
fn tick_style(style: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Style {
    Style::from(typeset(style(StyleRefinement::default()), text::CAPTION).tabular_nums().text_color(color::muted_foreground))
}

/// The axis under a plot.
#[derive(Clone, Copy)]
pub(crate) enum Bottom {
    /// The rows' names, the first and last under the plot's ends.
    Points(Prop<Vec<SharedString>>),
    /// The rows' names, each under the middle of its band.
    Bands(Memo<Vec<SharedString>>),
    /// Round values.
    Values(Memo<Ticks>),
}

/// The ones of `count` names that fit side by side in `wide` points, `gaps` between the first and the last, when each takes `each` points.
pub(crate) fn thinned(count: usize, each: f32, wide: f32, gaps: usize) -> Vec<f64> {
    let every = ((each + space::S4.0) * gaps.max(1) as f32 / wide).ceil().max(1.0);
    (0..count).step_by(every as usize).map(|i| i as f64).collect()
}

impl Bottom {
    /// The ticks of the axis under a plot of `count` rows, `wide` points wide.
    fn ticks(self, count: usize, wide: f32) -> Vec<f64> {
        let widest = |names: &Vec<SharedString>| names.iter().map(|n| measure(n, text::CAPTION)).fold(0.0, f32::max);
        match self {
            // The first and the last name move in by half their width to end with the plot.
            Self::Points(names) => names.with(|n| thinned(count.min(n.len()), widest(n) * 1.5, wide, count.saturating_sub(1))),
            Self::Bands(names) => names.with(|n| thinned(count.min(n.len()), widest(n), wide, count)),
            Self::Values(ticks) => ticks.with(|t| t.values.clone()),
        }
    }

    /// The room the texts take under a plot; none where nothing has a name.
    fn room(self) -> Points {
        let named = match self {
            Self::Points(names) => names.with(|n| !n.is_empty()),
            Self::Bands(names) => names.with(|n| !n.is_empty()),
            Self::Values(_) => true,
        };
        if named { space::S2 + text::CAPTION.line_height } else { space::S0 }
    }

    /// The text of the tick at `value`.
    fn text(self, value: f64) -> SharedString {
        let name = |names: &Vec<SharedString>| names.get(value as usize).cloned().unwrap_or_default();
        match self {
            Self::Points(names) => names.with(name),
            Self::Bands(names) => names.with(name),
            Self::Values(ticks) => ticks.with(|t| t.text(value)),
        }
    }
}

/// What the charts on two axes share.
#[derive(Clone, Copy)]
pub(crate) struct Frame {
    /// Screen readers name the plot by it.
    pub(crate) label: Prop<SharedString>,
    /// The height of the plot, a target for a finger's drag.
    pub(crate) height: Points,
    /// The value axis: its edge and its ticks.
    pub(crate) values: (AxisPlacement, Memo<Ticks>),
    /// The other axis.
    pub(crate) bottom: Bottom,
    /// How many rows there are.
    pub(crate) count: Memo<usize>,
    /// What the row under the pointer, the keys or a finger reads.
    pub(crate) reading: Memo<Option<Reading>>,
}

impl Frame {
    /// The plot: its grid under the marks `draw` adds, its axes in the room around it, a line and a card at the row a pointer, the keys or a finger is on.
    pub(crate) fn plot(self, draw: impl FnOnce(PlotElement) -> PlotElement, nearest: impl Fn(f32) -> Option<(u32, f32)> + Copy + 'static, report: impl Fn(Option<u32>) + Copy + 'static) -> View {
        let (edge, ticks) = self.values;
        let (count, bottom, reading) = (self.count, self.bottom, self.reading);
        let wide = signal(0.0_f32);
        let across = move || bottom.ticks(count.get(), wide.get());
        let plot = nsh_base::plot::plot()
            .y_scale(move || Some(Scale::Linear { domain: ticks.with(Ticks::domain), reverse: false }))
            .accessibility_label(move || Some(self.label.get()))
            .accessibility_value(move || reading.with(|r| r.as_ref().map(|r| PlotAccessibilityValue { text: Some(r.spoken()), ..PlotAccessibilityValue::default() })))
            .motion(plot_motion())
            .appear_generation(Some(AppearKey::from(0u32)))
            .w_full()
            .h(self.height)
            .rounded(radius::MD)
            .focus_visible(ringed)
            .tooltip_content(card(move || reading.get()))
            .tooltip_placement(TooltipPlacement::Pointer)
            .tooltip_offset(space::S3)
            .on_hover_change(move |index: &Option<u32>| report(*index))
            .child(nsh_base::plot::grid().y(move || Some(ticks.with(|t| t.values.clone()))).stroke_color(color::border).stroke_width(stroke::BORDER));
        let side = move |s: StyleRefinement| if edge == AxisPlacement::Right { s.pl(space::S2) } else { s.pr(space::S2) };
        let plot = draw(plot)
            .child(
                nsh_base::plot::plot_axis()
                    .placement(edge)
                    .tick_values(move || Some(ticks.with(|t| t.values.clone())))
                    .format(TickFormat::from_fn(move |v, _| ticks.with(|t| t.text(v))))
                    .label_style(tick_style(side)),
            )
            .child(
                nsh_base::plot::plot_axis()
                    .placement(AxisPlacement::Bottom)
                    .tick_values(move || Some(across()))
                    .format(TickFormat::from_fn(move |v, _| bottom.text(v)))
                    .label_style(tick_style(|s| s.pt(space::S2))),
            );
        let room = move |at: AxisPlacement| if at == edge { ticks.with(Ticks::room) } else { space::S0 };
        view()
            .relative()
            .ml(move || room(AxisPlacement::Left))
            .mr(move || room(AxisPlacement::Right))
            .mb(move || bottom.room())
            .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
            .child(plot)
            .children((!is_desktop()).then(|| scrub(nearest, reading, report)))
    }
}

/// The props of [`Marks`].
#[derive(Debug, Clone, PartialEq, Props)]
struct MarksProps {
    children: Prop<Children>,
}

/// A layer that makes its marks from the first to the last; NSH makes those of a region from the last to the first.
#[component]
fn Marks(props: MarksProps) -> impl IntoElement {
    view().absolute().inset(space::S0).pointer_events(PointerEvents::None).child(props.children)
}

/// The marks `make` gives for what `of` reads, made again when that changes and always in their order, in which bars stand and pile up.
pub(crate) fn in_order<K: 'static, E: IntoElement + 'static>(of: impl Fn() -> K + 'static, make: impl Fn(&K) -> Vec<E> + 'static) -> AnyElement {
    dynamic(move || marks().children(make(&of())))
}

/// The row of `count` in order from edge to edge that is nearest to `share` of the width, and where it stands.
pub(crate) fn nearest_point(count: usize, share: f32) -> Option<(u32, f32)> {
    let last = count.checked_sub(1)?;
    let row = (share * last as f32).round();
    Some((row as u32, if last == 0 { 0.5 } else { row / last as f32 }))
}

/// The row of `count` in bands that `share` of the width falls in, and the middle of its band.
pub(crate) fn nearest_band(count: usize, share: f32) -> Option<(u32, f32)> {
    let last = count.checked_sub(1)?;
    let row = ((share * count as f32) as usize).min(last);
    Some((row as u32, (row as f32 + 0.5) / count as f32))
}

/// How far a finger moves sideways to read a chart, or up and down to scroll the page past it.
const DRAG: PanActivation = PanActivation::horizontal(space::S2, space::S2);

/// The layer over a plot on touch screens: a finger drawn sideways picks the row `nearest` to it, with a line and its card there.
fn scrub(nearest: impl Fn(f32) -> Option<(u32, f32)> + Copy + 'static, reading: Memo<Option<Reading>>, report: impl Fn(Option<u32>) + Copy + 'static) -> View {
    let wide = signal(0.0_f32);
    let at = signal(None::<(u32, f32)>);
    let x = animated_value(0.0);
    let to = move |next: Option<(u32, f32)>| {
        if next.map(|n| n.0) != at.get_untracked().map(|a| a.0) {
            at.set(next);
            report(next.map(|n| n.0));
        }
        if let Some((_, share)) = next {
            x.set(share * wide.get_untracked());
        }
    };
    let pick = move |e: &ResponderEvent| {
        let share = e.location.x.0 / wide.get_untracked();
        if share.is_finite() {
            to(nearest(share.clamp(0.0, 1.0)));
        }
    };
    view()
        .absolute()
        .inset(space::S0)
        .test_id("scrub")
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .claim_touches(TouchClaim::on_pan(DRAG))
        .keep_touches(true)
        .on_responder_grant(pick)
        .on_responder_move(pick)
        .on_responder_release(move |_: &ResponderEvent| to(None))
        .on_responder_terminate(move |_: &ResponderEvent| to(None))
        .child(
            view()
                .absolute()
                .top(space::S0)
                .bottom(space::S0)
                .left(space::S0)
                .w(stroke::BORDER)
                .bg(color::muted_foreground)
                .opacity(move || if at.with(Option::is_some) { 1.0_f32 } else { 0.0 })
                .bind_transform(TransformKind::TranslateX, &x),
        )
        .child(float(move || at.get().map(|(_, share)| point(px(share * wide.get()), space::S0)), card(move || reading.get())))
}

/// A chart's title and, beside it or under it on narrow screens, its legend; a series alone needs no mark.
pub(crate) fn header(label: Prop<SharedString>, entries: impl Fn() -> Vec<Entry> + 'static) -> View {
    let entries = computed(entries);
    let item = move |i: usize| {
        let mark = computed(move || entries.with(|e| if e.len() > 1 { e.get(i).and_then(|e| e.mark) } else { None }));
        let name = move || entries.with(|e| e.get(i).map(|e| e.name.clone())).unwrap_or_default();
        let value = move || entries.with(|e| e.get(i).map(|e| e.value.clone())).unwrap_or_default();
        view()
            .flex_row()
            .items_center()
            .gap(space::S1_5)
            .child(dynamic(move || mark.get().map(|(series, mark)| key(series, mark))))
            .child(when(move || !name().is_empty(), move || typeset(text(name).number_of_lines(1), text::CAPTION).flex_shrink(1.0).text_color(color::muted_foreground)))
            .child(when(move || !value().is_empty(), move || typeset(text(value).number_of_lines(1), STRONG).tabular_nums().text_color(color::foreground)))
    };
    view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x(space::S4)
        .gap_y(space::S1)
        .child(typeset(text(label), text::LABEL).flex_shrink(1.0).role(AccessibilityRole::Header).text_color(color::foreground))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .flex_shrink(1.0)
                .gap_x(space::S4)
                .gap_y(space::S1)
                .child(each(move || (0..entries.with(Vec::len)).collect::<Vec<_>>(), |i| *i, move |i, _| item(i.get_untracked()))),
        )
}

/// A chart's title over a line that reads the part picked, or the whole while none is.
pub(crate) fn summary(label: Prop<SharedString>, entry: impl Fn() -> Entry + 'static) -> View {
    let entry = computed(entry);
    let name = move || entry.with(|e| e.name.clone());
    view()
        .child(typeset(text(label), text::LABEL).role(AccessibilityRole::Header).text_color(color::foreground))
        .child(
            view()
                .flex_row()
                .gap(space::S1_5)
                .child(when(move || !name().is_empty(), move || typeset(text(name).number_of_lines(1), text::BODY).flex_shrink(1.0).text_color(color::foreground)))
                .child(typeset(text(move || entry.with(|e| e.value.clone())).number_of_lines(1), text::BODY).flex_shrink_0().tabular_nums().text_color(color::muted_foreground)),
        )
}

/// A chart's title and legend over its plot.
pub(crate) fn chart(header: View, plot: impl IntoElement) -> View {
    view().w_full().min_w(space::S16 * 3.0).gap(space::S4).flex_shrink(1.0).min_h(auto()).child(header).child(plot)
}

/// The series of `values` that have any, by index.
pub(crate) fn shown(values: &[Vec<f64>]) -> Vec<usize> {
    (0..values.len()).filter(|i| !values[*i].is_empty()).collect()
}

/// The dot on series `i`'s line at the row under the pointer, ringed by the surface around it.
fn hover_dot(style: StyleRefinement, i: usize) -> StyleRefinement {
    style.size(space::S3).rounded(radius::FULL).border(stroke::LINE).border_color(color::background).bg(move || series_color(i))
}

/// Lines that draw in once and then follow their data; the pointer, the arrow keys or a finger reads a row.
#[component]
pub fn LineChart(props: LineChartProps, cx: Scope<LineChartEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let area = move || props.variant.get() == LineChartVariant::Area;
    let count = computed(move || props.values.with(|v| longest(v)));
    let digits = computed(move || props.values.with(|v| places(v.iter().flatten().copied())));
    let ticks = computed(move || {
        props.values.with(|v| {
            let all = || v.iter().flatten().copied().filter(|v| v.is_finite());
            Ticks::around(all().chain((area() && all().all(|v| v >= 0.0)).then_some(0.0)))
        })
    });
    let entries = move |at: Option<usize>| -> Vec<Entry> {
        let value = |i: usize| props.values.with(|v| at.map_or(v[i].last(), |row| v[i].get(row)).copied().unwrap_or(f64::NAN));
        let name = |i: usize| props.series.with(|s| s.get(i).cloned().unwrap_or_default());
        let entry = |i: usize| Entry { mark: Some((i, Mark::Trace)), name: name(i), value: figure(value(i), digits.get(), &props.unit.get()) };
        props.values.with(|v| shown(v)).into_iter().map(entry).collect()
    };
    let reading = computed(move || {
        let row = hovered.get().map(|r| r as usize).filter(|r| *r < count.get())?;
        Some(Reading { title: props.ticks.with(|t| t.get(row).cloned().unwrap_or_default()), entries: entries(Some(row)) })
    });
    let line = move |i: usize| {
        let wash = move || {
            let faint = move |share: f32| series_color(i).opacity(share);
            nsh_base::plot::area()
                .y1(field(i))
                .curve(Curve::Linear)
                .background_style(move |s: StyleRefinement| s.bg_linear_to_b().gradient_from(move || faint(WASH)).gradient_to(move || faint(opacity::CHOSEN)))
        };
        let trace = nsh_base::plot::line()
            .y(field(i))
            .curve(Curve::Linear)
            .dot(move || count.get() == 1)
            .dot_style(move |s: StyleRefinement| s.size(space::S2).rounded(radius::FULL).bg(move || series_color(i)))
            .hover_dot_style(move |s: StyleRefinement| hover_dot(s, i))
            .stroke_color(move || series_color(i))
            .stroke_width(stroke::LINE)
            .inline_style(dashed(i));
        view().absolute().inset(space::S0).pointer_events(PointerEvents::None).child(when(area, wash)).child(trace)
    };
    let frame = Frame { label: props.label, height: touch_height(HEIGHT), values: (AxisPlacement::Left, ticks), bottom: Bottom::Points(props.ticks), count, reading };
    let report = move |row: Option<u32>| {
        hovered.set(row);
        cx.emit(LineChartEvent::Hover(row));
    };
    let plot = frame.plot(
        move |plot| {
            plot.data(move || props.values.with(|v| rows(v)))
                .cross_line_style(|s: StyleRefinement| s.w(stroke::BORDER).bg(color::input))
                .child(each(move || (0..props.values.with(Vec::len)).collect::<Vec<_>>(), |i| *i, move |i, _| line(i.get_untracked())))
        },
        move |share| nearest_point(count.get_untracked(), share),
        report,
    );
    chart(header(props.label, move || entries(None)), plot)
}
