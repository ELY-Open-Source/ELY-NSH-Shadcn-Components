//! 0220 RadarChart: several measures around a center, each series the polygon through its values.

use std::f32::consts::TAU;

use nsh_base::plot::{AppearKey, PlotAccessibilityValue, Scale};
use nsh_core::{element::StyleRefinement, prelude::*};

use crate::{
    adaptive::{touch_min, touch_slop},
    styled::{
        chart_legend::{Mark, WASH, dashed, pick, series_color},
        chart_tooltip::{Entry, Reading, card, float},
        line_chart::{Ticks, chart, field, figure, header, places, plot_motion, rows, shown},
        look::ringed,
        text::typeset,
    },
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`RadarChart`]; `filled` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum RadarChartVariant {
    /// Polygons with a wash of their color.
    #[default]
    Filled,
    /// Lines only, a dot on each axis.
    Outline,
}

/// The props of [`RadarChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadarChartProps {
    /// The title; screen readers name the chart by it.
    pub label: Prop<SharedString>,
    /// The measures' names, clockwise from the top.
    #[prop(default)]
    pub axes: Prop<Vec<SharedString>>,
    /// The series' names; their order gives them their colors and dashes.
    #[prop(default)]
    pub series: Prop<Vec<SharedString>>,
    /// Each series' values, one per measure, all on one scale from 0; a series without values is hidden and keeps its color.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<RadarChartVariant>,
}

/// What a [`RadarChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadarChartEvent {
    /// Another measure is under the pointer, the arrow keys, or picked by its name: its index, or `null` when none is.
    #[args(index)]
    Hover(Option<u32>),
}

/// The height of the chart and the greatest width of its names' ends.
const SIDE: f32 = space::S16.0 * 4.0;

/// The radius of the polygons.
const REACH: f32 = space::S16.0 + space::S8.0;

/// The height of a measure's name.
const NAME: f32 = space::S6.0;

/// The angle of measure `i` of `count`, clockwise from the top.
fn angle(i: usize, count: usize) -> f32 {
    TAU * i as f32 / count.max(1) as f32
}

/// `name` of measure `i` of `count`, past the end of its axis: over or under it in the middle, to its side elsewhere.
fn placed(name: impl IntoElement, i: usize, count: usize) -> View {
    let (across, up) = angle(i, count).sin_cos();
    let out = REACH + space::S1.0;
    let anchor = view().absolute().h(px(NAME)).top(px(SIDE / 2.0 - out * up - NAME / 2.0 * (1.0 + up)));
    let anchor = if across.abs() < 0.1 {
        anchor.left(space::S0).right(space::S0).items_center()
    } else if across > 0.0 {
        anchor.left(relative(0.5)).right(space::S0).pl(px(out * across)).items_start()
    } else {
        anchor.right(relative(0.5)).left(space::S0).pr(px(out * -across)).items_end()
    };
    anchor.pointer_events(PointerEvents::BoxNone).child(name)
}

/// Polygons that open once from the center and then follow their data; a measure under the pointer or the arrow keys, or picked by its name, reads each series.
#[component]
pub fn RadarChart(props: RadarChartProps, cx: Scope<RadarChartEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let wide = signal(0.0_f32);
    let report = move |axis: Option<u32>| {
        hovered.set(axis);
        cx.emit(RadarChartEvent::Hover(axis));
    };
    let filled = move || props.variant.get() == RadarChartVariant::Filled;
    let count = computed(move || props.axes.with(Vec::len));
    let axis = move || hovered.get().map(|a| a as usize).filter(|a| *a < count.get());
    let name = move |names: Prop<Vec<SharedString>>, i: usize| names.with(|n| n.get(i).cloned().unwrap_or_default());
    let digits = computed(move || props.values.with(|v| places(v.iter().flatten().copied())));
    let ticks = computed(move || props.values.with(|v| Ticks::around(v.iter().flatten().copied().map(|v| v.max(0.0)).chain([0.0]))));
    let entries = move |axis: Option<usize>| -> Vec<Entry> {
        let value = |s: usize| axis.map(|a| figure(props.values.with(|v| v[s].get(a).copied().unwrap_or(f64::NAN)), digits.get(), "")).unwrap_or_default();
        props.values.with(|v| shown(v)).into_iter().map(|s| Entry { mark: Some((s, Mark::Trace)), name: name(props.series, s), value: value(s) }).collect()
    };
    let reading = computed(move || axis().map(|a| Reading { title: name(props.axes, a), entries: entries(Some(a)) }));
    let polygon = move |s: usize| {
        nsh_base::plot::radial_line()
            .radius(field(s))
            .closed(true)
            .outer_radius(px(REACH))
            .stroke_color(move || series_color(s))
            .stroke_width(stroke::LINE)
            .inline_style(dashed(s))
            .background_style(move |st: StyleRefinement| st.bg(move || if filled() { series_color(s).opacity(WASH) } else { AdaptiveColor::TRANSPARENT }))
            .dot(move || !filled())
            .dot_style(move |st: StyleRefinement| st.size(space::S1_5).rounded(radius::FULL).bg(move || series_color(s)))
            .hover_dot_style(move |st: StyleRefinement| st.size(space::S3).rounded(radius::FULL).border(stroke::LINE).border_color(color::background).bg(move || series_color(s)))
    };
    let plot = nsh_base::plot::plot()
        .data(move || props.values.with(|v| rows(v)))
        .y_scale(move || Some(Scale::Linear { domain: ticks.with(Ticks::domain), reverse: false }))
        .accessibility_label(move || Some(props.label.get()))
        .accessibility_value(move || reading.with(|r| r.as_ref().map(|r| PlotAccessibilityValue { text: Some(r.spoken()), ..PlotAccessibilityValue::default() })))
        .motion(plot_motion())
        .appear_generation(Some(AppearKey::from(0u32)))
        .size(px(REACH * 2.0))
        .rounded(radius::FULL)
        .focus_visible(ringed)
        .on_hover_change(move |index: &Option<u32>| report(*index))
        .child(nsh_base::plot::radial_grid().rings(move || ticks.with(|t| t.values().iter().copied().skip(1).collect::<Vec<_>>())).spokes(true).outer_radius(px(REACH)).stroke_color(color::border).stroke_width(stroke::BORDER))
        .child(each(move || (0..props.values.with(Vec::len)).collect::<Vec<_>>(), |s| *s, move |s, _| polygon(s.get_untracked())));
    let measure = move |i: usize, count: usize| {
        let on = move || axis() == Some(i);
        let toggle = pick(move || name(props.axes, i), on, move |next| report(next.then_some(i as u32)))
            .h(px(NAME))
            .min_w(touch_min())
            .max_w(relative(1.0))
            .justify_center()
            .hit_slop(touch_slop(nsh_core::Size::new(touch_min(), px(NAME))))
            .child(typeset(text(move || name(props.axes, i)).number_of_lines(1), text::CAPTION).text_color(move || if on() { color::accent_foreground() } else { color::muted_foreground() }).style_when(on, |s| s.font_weight(FontWeight(text::LABEL.weight))));
        placed(toggle, i, count)
    };
    let tip = float(
        move || {
            axis().map(|a| {
                let (across, up) = angle(a, count.get()).sin_cos();
                point(px(wide.get() / 2.0 + REACH * across), px(SIDE / 2.0 - REACH * up))
            })
        },
        card(move || reading.get()),
    );
    let all = move || (0..count.get()).map(|i| (i, count.get())).collect::<Vec<_>>();
    let radar = view()
        .relative()
        .h(px(SIDE))
        .items_center()
        .justify_center()
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(plot)
        .child(each(all, |a| *a, move |a, _| measure(a.get_untracked().0, a.get_untracked().1)))
        .child(tip);
    chart(header(props.label, move || entries(None)), radar)
}
