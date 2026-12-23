//! 0221 Sparkline: a trace small enough for a table cell, its last point marked in vermilion beside the last value (reference image 5 trace, image 7 readout).

use nsh_base::plot::{AppearKey, BandScale, Curve, DotRadius, Scale};
use nsh_core::{element::RowAccessor, prelude::*};

use crate::{
    Size,
    styled::{
        line_chart::{key, plot_motion, reading, rows},
        text::typeset,
    },
    tokens::{color, space, stroke, text},
};

/// The look of a [`Sparkline`]; `line` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SparklineVariant {
    /// A trace.
    #[default]
    Line,
    /// A bar per value.
    Bars,
}

/// The props of [`Sparkline`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SparklineProps {
    /// What screen readers call it; shown before the trace.
    pub label: Prop<SharedString>,
    /// The values, oldest first.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// The unit after the last value.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SparklineVariant>,
    /// The trace's box: 64 by 16, 128 by 32 or 192 by 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The trace's height at `size`; its width is four times that.
fn tall(size: Size) -> Points {
    match size {
        Size::Small => space::S4,
        Size::Default => space::S6,
        Size::Large => space::S8,
    }
}

/// A sparkline: the trace draws in from the left; the last value reads out with its change since the first.
#[component]
pub fn Sparkline(props: SparklineProps) -> impl IntoElement {
    let last = move || props.values.with(|v| v.last().copied().unwrap_or(f64::NAN));
    let change = move || props.values.with(|v| v.last().zip(v.first()).map_or(0.0, |(l, f)| l - f));
    let trace = dynamic(move || {
        let h = tall(props.size.get());
        let bars = props.variant.get() == SparklineVariant::Bars;
        let mut band = BandScale::default();
        band.padding_inner = Percentage(0.2);
        let marks = nsh_base::plot::plot()
            .data(move || {
                props.values.with(|v| {
                    let at_end = |i: usize| i + 1 == v.len();
                    let body = v.iter().enumerate().map(|(i, x)| if bars && at_end(i) { f64::NAN } else { *x }).collect();
                    rows(&[body, v.iter().enumerate().map(|(i, x)| if at_end(i) { *x } else { f64::NAN }).collect()])
                })
            })
            .interactive(false)
            .accessibility_label(move || Some(props.label.get()))
            .motion(plot_motion())
            .appear_generation(Some(AppearKey::from(0u32)))
            .w(h * 4.0)
            .h(h);
        if bars {
            marks.x_scale(Some(Scale::Band(band))).child(nsh_base::plot::bar().value(RowAccessor::key(key(0))).stack(Some(SharedString::from("all"))).stagger(Percentage(0.5)).fill_color(color::foreground))
                .child(nsh_base::plot::bar().value(RowAccessor::key(key(1))).stack(Some(SharedString::from("all"))).fill_color(color::accent))
        } else {
            marks
                .child(nsh_base::plot::line().y(RowAccessor::key(key(0))).curve(Curve::Linear).stroke_color(color::foreground).stroke_width(stroke::ICON))
                .child(nsh_base::plot::dot().value(RowAccessor::key(key(1))).r(DotRadius::Points(stroke::BORDER)).fill_color(color::accent).stroke_color(color::accent).stroke_width(stroke::HAIRLINE))
        }
    });
    view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(space::S2)
        .child(typeset(text(props.label), text::MICRO).flex_shrink(1.0).uppercase().text_color(color::muted_foreground))
        .child(trace)
        .child(typeset(text(move || reading(last(), &props.unit.get())), text::LABEL).text_color(color::foreground))
        .child(typeset(text(move || format!("{}{:.1}", if change() >= 0.0 { "▲" } else { "▼" }, change().abs())), text::MICRO).text_color(move || if change() >= 0.0 { color::foreground() } else { color::accent() }))
}
