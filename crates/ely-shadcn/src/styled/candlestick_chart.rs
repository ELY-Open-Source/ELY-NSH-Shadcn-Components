//! 0224 CandlestickChart: open, high, low and close per period, rises hollow in ink, falls solid vermilion (reference image 7 readout, image 10 TANKLEVEL columns).

use nsh_base::plot::{AppearKey, AxisPlacement, BandScale, BarBase, DotRadius, Scale, TickFormat};
use nsh_core::{element::RowAccessor, prelude::*};

use crate::{
    adaptive::touch_height,
    styled::{
        line_chart::{HEIGHT, axis_room, chart_header, even, key, plot_motion, rows, scrub, tick_style},
        text::typeset,
    },
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`CandlestickChart`]; `candle` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CandlestickChartVariant {
    /// A body from open to close on a wick.
    #[default]
    Candle,
    /// A wick with square ticks at the open and the close.
    Ohlc,
}

/// The props of [`CandlestickChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CandlestickChartProps {
    /// The caption; screen readers name the chart by it.
    pub label: Prop<SharedString>,
    /// Each period: `[open, high, low, close]`.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The period names along the bottom axis.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The unit after each value.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The words for a rise and a fall.
    #[prop(default)]
    pub legend: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CandlestickChartVariant>,
}

/// What a [`CandlestickChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CandlestickChartEvent {
    /// The cross line moved to another period; `null` once the pointer leaves.
    #[args(index)]
    Hover(Option<u32>),
}

/// The columns: high, low, then a rise's and a fall's top and base (empty on the other kind), then open and close.
fn columns(periods: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let mut out = vec![Vec::new(); 8];
    for p in periods {
        let [open, high, low, close] = [0, 1, 2, 3].map(|i| p.get(i).copied().unwrap_or(f64::NAN));
        let rise = close >= open;
        let pick = |up: bool, v: f64| if up { v } else { f64::NAN };
        for (i, v) in [high, low, pick(rise, close), pick(rise, open), pick(!rise, open), pick(!rise, close), open, close].into_iter().enumerate() {
            out[i].push(v);
        }
    }
    out
}

/// Candles: wicks and bodies grow in one period after another; the cross line reads out the period's open, high, low and close and whether it rose.
#[component]
pub fn CandlestickChart(props: CandlestickChartProps, cx: Scope<CandlestickChartEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let table = computed(move || props.values.with(|v| columns(v)));
    let latest = move || hovered.get().map(|r| r as usize).or_else(|| props.values.with(Vec::len).checked_sub(1));
    let readout = dynamic(move || {
        view().flex_row().flex_wrap().items_center().gap(space::S2).children(latest().and_then(|r| props.values.with(|v| v.get(r).cloned())).map(|p| {
            let rise = p.get(3) >= p.get(0);
            let word = props.legend.with(|l| l.get(if rise { 0 } else { 1 }).cloned().unwrap_or_default());
            let tone = move || if rise { color::foreground() } else { color::accent() };
            let r = latest().unwrap_or(0);
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(typeset(text(props.ticks.with(|t| t.get(r).cloned().unwrap_or_default())), text::MICRO).uppercase().text_color(color::muted_foreground))
                .child(typeset(text(format!("{:.2} {:.2} {:.2} {:.2} {}", p[0], p[1], p[2], p[3], props.unit.get())), text::LABEL).text_color(color::foreground))
                .child(typeset(text(word), text::MICRO).uppercase().px(space::S1).rounded(radius::NONE).border(stroke::HAIRLINE).border_color(tone).text_color(tone))
        }))
    });
    let report = move |row: Option<u32>| {
        hovered.set(row);
        cx.emit(CandlestickChartEvent::Hover(row));
    };
    let chart = dynamic(move || {
        let ohlc = props.variant.get() == CandlestickChartVariant::Ohlc;
        let mut band = BandScale::default();
        band.padding_inner = Percentage(0.35);
        band.padding_outer = Percentage(0.15);
        let field = |i: usize| RowAccessor::key(key(i));
        let wick = |top: usize, base: usize, tone: fn() -> AdaptiveColor| nsh_base::plot::rule().value(field(top)).base(BarBase::Row(field(base))).stagger(Percentage(0.5)).stroke_color(tone).stroke_width(if ohlc { stroke::BORDER } else { stroke::HAIRLINE });
        let base = nsh_base::plot::plot()
            .data(move || table.with(|t| rows(t)))
            .y(Some(field(0)))
            .x_scale(Some(Scale::Band(band)))
            .accessibility_label(move || Some(props.label.get()))
            .motion(plot_motion())
            .appear_generation(Some(AppearKey::from(0u32)))
            .w_full()
            .h(touch_height(HEIGHT))
            .cross_line_style(|s| s.w(stroke::HAIRLINE).bg(color::muted_foreground))
            .on_hover_change(move |index: &Option<u32>| report(*index))
            .child(nsh_base::plot::grid().ticks(4).stroke_color(color::border).stroke_width(stroke::HAIRLINE))
            .child(wick(0, 1, color::foreground))
            .child(nsh_base::plot::plot_axis().placement(AxisPlacement::Right).ticks(4).label_style(tick_style()).line_style(|s| s.bg(color::foreground)))
            .child(nsh_base::plot::plot_axis().placement(AxisPlacement::Bottom).format(TickFormat::from_fn(move |_, i| props.ticks.with(|t| t.get(i).cloned().unwrap_or_default()))).label_style(tick_style()).line_style(|s| s.bg(color::foreground)));
        let marks = if ohlc {
            base
                .child(nsh_base::plot::dot().value(field(6)).r(DotRadius::Points(stroke::BORDER)).fill_color(color::foreground))
                .child(nsh_base::plot::dot().value(field(7)).r(DotRadius::Points(stroke::BORDER)).fill_color(color::accent))
        } else {
            base
                .child(nsh_base::plot::bar().value(field(2)).base(BarBase::Row(field(3))).stagger(Percentage(0.5)).inactive_opacity(Some(Percentage(0.4))).fill_color(color::card).stroke_color(color::foreground).stroke_width(stroke::BORDER))
                .child(nsh_base::plot::bar().value(field(4)).base(BarBase::Row(field(5))).stagger(Percentage(0.5)).inactive_opacity(Some(Percentage(0.4))).fill_color(color::accent))
        };
        view()
            .relative()
            .mr(move || props.values.with(|v| axis_room(v.iter().flatten().copied(), 4)))
            .mb(text::MICRO.line_height)
            .child(marks)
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
