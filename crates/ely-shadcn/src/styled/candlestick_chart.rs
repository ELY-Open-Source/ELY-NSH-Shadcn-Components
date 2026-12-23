//! 0224 CandlestickChart: where a value opened, closed and ranged in each period, rises pale under a line, falls solid.

use nsh_base::plot::{AxisPlacement, BandScale, BarBase, BarCornerRadii, Scale};
use nsh_core::prelude::*;

use crate::{
    adaptive::touch_height,
    styled::{
        chart_legend::{Mark, WASH},
        chart_tooltip::{Entry, Reading},
        line_chart::{Bottom, Frame, HEIGHT, Ticks, chart, field, figure, header, in_order, nearest_band, places, rows},
    },
    tokens::{color, opacity, space, stroke},
};

/// The look of a [`CandlestickChart`]; `candle` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CandlestickChartVariant {
    /// A body from open to close on a line from low to high.
    #[default]
    Candle,
    /// A line from low to high, the open marked at its left and the close at its right.
    Ohlc,
}

/// The props of [`CandlestickChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CandlestickChartProps {
    /// The title; screen readers name the chart by it.
    pub label: Prop<SharedString>,
    /// Each period: `[open, high, low, close]`.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The periods' names under the chart; where they would run together, every few are shown.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The unit after each value.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The words for a rise and a fall, then for the open, the high, the low and the close.
    #[prop(default)]
    pub legend: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CandlestickChartVariant>,
}

/// What a [`CandlestickChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CandlestickChartEvent {
    /// The pointer, an arrow key or a finger moved to another period: its index, or `null` once it left.
    #[args(index)]
    Hover(Option<u32>),
}

/// A period; its numbers are not numbers where one is missing.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Period {
    open: f64,
    high: f64,
    low: f64,
    close: f64,
}

impl Period {
    fn of(values: &[f64]) -> Self {
        let [open, high, low, close] = [0, 1, 2, 3].map(|i| values.get(i).copied().filter(|v| v.is_finite()).unwrap_or(f64::NAN));
        Self { open, high, low, close }
    }

    /// Whether it closed where it opened or higher; unknown without both.
    fn rose(&self) -> Option<bool> {
        self.close.partial_cmp(&self.open).map(|order| order.is_ge())
    }

    /// The lower and the upper end of its body, at least `least` apart.
    fn body(&self, least: f64) -> (f64, f64) {
        let (lo, hi) = (self.open.min(self.close), self.open.max(self.close));
        let more = ((least - (hi - lo)) / 2.0).max(0.0);
        (lo - more, hi + more)
    }
}

/// What the marks read of a period; the first three of every one, the others of the rises or of the falls.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Column {
    /// Where the body starts.
    Foot,
    /// Where the mark at the open starts.
    Open,
    /// Where the mark at the close starts.
    Close,
    Low,
    /// The lower end of the body.
    Under,
    /// The upper end of the body.
    Over,
    High,
    /// The length of the body but its line.
    Body,
    /// The thickness of a line.
    Line,
}

/// The columns of every period, then those of the rises, then those of the falls.
const EVERY: [Column; 3] = [Column::Foot, Column::Open, Column::Close];
const KIND: [Column; 6] = [Column::Low, Column::Under, Column::Over, Column::High, Column::Body, Column::Line];

impl Column {
    /// Its place among the plot's columns, for the rises or the falls.
    fn at(self, rises: bool) -> usize {
        let of = |columns: &[Column]| columns.iter().position(|c| *c == self);
        of(&EVERY).or_else(|| of(&KIND).map(|at| EVERY.len() + at + if rises { 0 } else { KIND.len() })).expect("a column is in one of the two lists")
    }

    /// `period`'s value, its lines `line` thick.
    fn of(self, period: &Period, line: f64) -> f64 {
        let (foot, head) = period.body(line);
        match self {
            Self::Foot | Self::Under => foot,
            Self::Open => period.open - line / 2.0,
            Self::Close => period.close - line / 2.0,
            Self::Low => period.low,
            Self::Over => head,
            Self::High => period.high,
            Self::Body => head - foot - line,
            Self::Line => line,
        }
    }
}

/// The plot's columns for `periods`; a rise is empty in those of the falls and a fall in those of the rises.
fn columns(periods: &[Period], line: f64) -> Vec<Vec<f64>> {
    let every = EVERY.map(|column| periods.iter().map(|p| column.of(p, line)).collect());
    let kind = |rises: bool| KIND.map(|column| periods.iter().map(|p| if p.rose() == Some(rises) { column.of(p, line) } else { f64::NAN }).collect());
    every.into_iter().chain(kind(true)).chain(kind(false)).collect()
}

/// The bands of the periods, narrow enough to stay apart.
fn band() -> BandScale {
    let mut band = BandScale::default();
    band.padding_inner = Percentage(0.4);
    band.padding_outer = Percentage(0.2);
    band.max_band_width = Some(space::S4);
    band
}

/// Candles that grow in once and then follow their data; the period under the pointer, the arrow keys or a finger reads its numbers.
#[component]
pub fn CandlestickChart(props: CandlestickChartProps, cx: Scope<CandlestickChartEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let candle = move || props.variant.get() == CandlestickChartVariant::Candle;
    let periods = computed(move || props.values.with(|v| v.iter().map(|p| Period::of(p)).collect::<Vec<_>>()));
    let names = computed(move || props.ticks.get());
    let count = computed(move || periods.with(Vec::len));
    let digits = computed(move || props.values.with(|v| places(v.iter().flatten().copied())));
    let ticks = computed(move || periods.with(|p| Ticks::around(p.iter().flat_map(|p| [p.open, p.high, p.low, p.close]))));
    let entries = move |row: usize| -> Vec<Entry> {
        let Some(period) = periods.with(|p| p.get(row).copied()) else { return Vec::new() };
        let word = |i: usize| props.legend.with(|l| l.get(i).cloned().unwrap_or_default());
        let way = period.rose().map(|rose| if rose { (Mark::Rise, word(0)) } else { (Mark::Fall, word(1)) });
        let number = |(i, value): (usize, f64)| Entry { mark: None, name: word(i + 2), value: figure(value, digits.get(), &props.unit.get()) };
        let numbers = [period.open, period.high, period.low, period.close].into_iter().enumerate().map(number);
        way.map(|(mark, name)| Entry { mark: Some((0, mark)), name, value: SharedString::default() }).into_iter().chain(numbers).collect()
    };
    let reading = computed(move || {
        let row = hovered.get().map(|r| r as usize).filter(|r| *r < count.get())?;
        Some(Reading { title: names.with(|n| n.get(row).cloned().unwrap_or_default()), entries: entries(row) })
    });
    let faded = Some(Percentage(opacity::DISABLED));
    let marks = move |rises: bool, candle: bool| {
        let tone = if rises { color::success } else { color::destructive };
        let of = move |column: Column| field(column.at(rises));
        let wick = move |from: Column, to: Column| {
            nsh_base::plot::rule().value(of(to)).base(BarBase::Row(of(from))).inactive_opacity(faded).stroke_color(tone).stroke_width(if candle { stroke::BORDER } else { stroke::LINE })
        };
        // Rises and falls share a stack, which keeps them in the middle of the band; the other kind adds nothing to a period.
        let bar = move |stack: &'static str, from: Column, length: Column, strength: f32, corners: Corners<Points>| {
            nsh_base::plot::bar()
                .value(of(length))
                .base(BarBase::Row(of(from)))
                .stack(Some(SharedString::from(stack)))
                .corner_radii(BarCornerRadii::from(corners))
                .inactive_opacity(faded)
                .fill_color(move || tone().opacity(strength))
        };
        if !candle {
            let mark = |stack, from| bar(stack, from, Column::Line, 1.0, Corners::default()).into_element();
            return vec![wick(Column::Low, Column::High).into_element(), mark("open", Column::Open), mark("close", Column::Close)];
        }
        let foot = Corners { bottom_left: stroke::BORDER, bottom_right: stroke::BORDER, ..Corners::default() };
        vec![
            wick(Column::Low, Column::Under).into_element(),
            wick(Column::Over, Column::High).into_element(),
            bar("body", Column::Foot, Column::Body, if rises { WASH } else { 1.0 }, foot).into_element(),
            bar("body", Column::Foot, Column::Line, 1.0, Corners::default()).into_element(),
        ]
    };
    let frame = Frame { label: props.label, height: touch_height(HEIGHT), values: (AxisPlacement::Right, ticks), bottom: Bottom::Bands(names), count, reading };
    let report = move |row: Option<u32>| {
        hovered.set(row);
        cx.emit(CandlestickChartEvent::Hover(row));
    };
    let plot = frame.plot(
        move |plot| {
            plot.data(move || periods.with(|p| rows(&columns(p, ticks.with(|t| t.span(stroke::LINE))))))
                .y(Some(field(Column::Foot.at(true))))
                .x_scale(Some(Scale::Band(band())))
                .child(in_order(candle, move |candle| [true, false].into_iter().flat_map(|rises| marks(rises, *candle)).collect()))
        },
        move |share| nearest_band(count.get_untracked(), share),
        report,
    );
    chart(header(props.label, move || count.get().checked_sub(1).map(entries).unwrap_or_default()), plot)
}
