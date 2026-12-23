//! 0220 RadarChart: series as closed polygons over a polygon grid, an axis picked by its name or the pointer (reference image 4 dial ticks, image 5 graticule).

use std::f32::consts::TAU;

use nsh_base::plot::{AppearKey, Scale};
use nsh_core::{element::RowAccessor, prelude::*};

use crate::{
    adaptive::touch_slop,
    motion::state_transition,
    styled::{
        line_chart::{chart_header, ink, key, plot_motion, reading, rows},
        text::typeset,
    },
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`RadarChart`]; `filled` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum RadarChartVariant {
    /// Tinted polygons.
    #[default]
    Filled,
    /// Polygon outlines with a dot on each vertex.
    Outline,
}

/// The props of [`RadarChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadarChartProps {
    /// The caption; screen readers name the chart by it.
    pub label: Prop<SharedString>,
    /// The axis names, clockwise from 12 o'clock.
    #[prop(default)]
    pub axes: Prop<Vec<SharedString>>,
    /// The series names.
    #[prop(default)]
    pub series: Prop<Vec<SharedString>>,
    /// Each series' values, one per axis.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<RadarChartVariant>,
}

/// What a [`RadarChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadarChartEvent {
    /// Another axis is under the pointer or picked; `null` when none.
    #[args(index)]
    Hover(Option<u32>),
}

/// The plot's side.
const SIDE: f32 = space::S9.0 * 4.0;
/// The polygon's share of the plot's radius; the axis names sit past it.
const REACH: f32 = 0.72;
/// Rings of the grid.
const RINGS: usize = 4;

/// A radar: the polygons draw out from the center; an axis name is a toggle that picks its spoke, so touch and keys read each value.
#[component]
pub fn RadarChart(props: RadarChartProps, cx: Scope<RadarChartEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let report = move |row: Option<u32>| {
        hovered.set(row);
        cx.emit(RadarChartEvent::Hover(row));
    };
    let top = computed(move || props.values.with(|v| v.iter().flatten().fold(0.0_f64, |m, x| m.max(*x))).max(f64::EPSILON));
    let name = move |names: Prop<Vec<SharedString>>, i: usize| names.with(|n| n.get(i).cloned().unwrap_or_default());
    let readout = dynamic(move || {
        let axis = hovered.get().map(|a| a as usize);
        view()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(space::S3)
            .children(axis.map(|a| typeset(text(name(props.axes, a)), text::LABEL).uppercase().text_color(color::foreground)))
            .children((0..props.values.with(Vec::len)).map(|s| {
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S1)
                    .child(view().size(space::S2).rounded(radius::NONE).bg(move || ink(s)))
                    .child(typeset(text(name(props.series, s)), text::MICRO).uppercase().text_color(color::muted_foreground))
                    .children(axis.map(|a| typeset(text(reading(props.values.with(|v| v[s].get(a).copied().unwrap_or(f64::NAN)), "")), text::LABEL).text_color(color::foreground)))
            }))
    });
    let chart = dynamic(move || {
        let filled = props.variant.get() == RadarChartVariant::Filled;
        let (count, axes) = (props.values.with(Vec::len), props.axes.with(Vec::len));
        let reach = relative(REACH);
        let label = move |a: usize| {
            let angle = TAU * a as f32 / axes.max(1) as f32;
            let (w, h) = (space::S9.0 * 1.5, space::S5.0);
            let r = SIDE / 2.0 * (REACH + (1.0 - REACH) / 2.0);
            let on = move || hovered.get() == Some(a as u32);
            state_transition(nsh_base::toggle())
                .pressed(move || on())
                .accessibility_label(move || Some(name(props.axes, a)))
                .on_change(move |next: &bool| report(next.then_some(a as u32)))
                .hit_slop(touch_slop(nsh_core::Size::new(px(w), px(h))))
                .absolute()
                .left(px(SIDE / 2.0 + r * angle.sin() - w / 2.0))
                .top(px(SIDE / 2.0 - r * angle.cos() - h / 2.0))
                .w(px(w))
                .h(px(h))
                .items_center()
                .justify_center()
                .rounded(radius::NONE)
                .border(stroke::HAIRLINE)
                .border_color(move || if on() { color::accent() } else { AdaptiveColor::TRANSPARENT })
                .child(typeset(text(move || name(props.axes, a)), text::MICRO).uppercase().text_color(move || if on() { color::accent() } else { color::muted_foreground() }))
        };
        view()
            .relative()
            .size(px(SIDE))
            .child(
                nsh_base::plot::plot()
                    .data(move || props.values.with(|v| rows(v)))
                    .y_scale(Some(Scale::Linear { domain: Some([0.0, top.get()]), reverse: false }))
                    .accessibility_label(move || Some(props.label.get()))
                    .motion(plot_motion())
                    .appear_generation(Some(AppearKey::from(0u32)))
                    .absolute()
                    .inset(space::S0)
                    .dot_style(|s| s.size(space::S2).rounded(radius::NONE).bg(color::card).border(stroke::BORDER).border_color(color::accent))
                    .on_hover_change(move |index: &Option<u32>| report(*index))
                    .child(nsh_base::plot::radial_grid().rings((1..=RINGS).map(|i| top.get_untracked() * i as f64 / RINGS as f64).collect::<Vec<_>>()).spokes(true).outer_radius(reach).stroke_color(color::border).stroke_width(stroke::HAIRLINE))
                    .children((0..count).map(move |s| {
                        let mark = nsh_base::plot::radial_line().radius(RowAccessor::key(key(s))).closed(true).outer_radius(reach).stroke_color(move || ink(s)).stroke_width(stroke::BORDER);
                        if filled {
                            mark.background_style(move |st| st.bg(move || ink(s)).opacity(0.18))
                        } else {
                            mark.dot(true).dot_style(move |st| st.size(space::S1 + stroke::HAIRLINE).rounded(radius::NONE).bg(move || ink(s)))
                        }
                    })),
            )
            .children((0..axes).map(label))
    });
    view()
        .gap(space::S2)
        .flex_shrink(1.0)
        .min_h(auto())
        .max_w(relative(1.0))
        .child(chart_header(props.label, readout))
        .child(view().items_center().child(chart))
}
