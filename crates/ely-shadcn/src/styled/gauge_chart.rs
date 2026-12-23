//! 0228 GaugeChart: a value on a 270° dial that sweeps round to each new reading (reference image 4 0301 KNOB ANGLE 270°, tick ring 10°).

use nsh_base::plot::AppearKey;
use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{line_chart::plot_motion, text::typeset},
    tokens::{TypeStyle, color, dial, motion, space, stroke, text},
};

/// The look of a [`GaugeChart`]; `arc` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum GaugeChartVariant {
    /// A thick band with a vermilion redline over its last tenth.
    #[default]
    Arc,
    /// A tick ring and a needle.
    Meter,
}

/// The props of [`GaugeChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct GaugeChartProps {
    /// The caption; screen readers name the gauge by it.
    pub label: Prop<SharedString>,
    /// The reading, from 0 to `max`.
    #[prop(default)]
    pub value: Prop<f64>,
    /// The top of the scale.
    #[prop(default)]
    pub max: Prop<f64>,
    /// The unit after the reading.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The words at the two ends of the scale.
    #[prop(default)]
    pub marks: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<GaugeChartVariant>,
    /// The dial: 128, 192 or 256 pt across.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The dial's side at `size`, and the reading's type.
fn dial_side(size: Size) -> (f32, TypeStyle) {
    match size {
        Size::Small => (space::S9.0 * 2.0, text::TITLE),
        Size::Default => (space::S9.0 * 3.0, text::READOUT),
        Size::Large => (space::S9.0 * 4.0, text::READOUT_XL),
    }
}

/// The share of the scale past which the band turns vermilion.
const REDLINE: f32 = 0.9;
/// A tick's half width, in radians.
const TICK: f32 = 0.008;

/// A gauge: the value arc and the needle sweep to each reading over `SLOW`; the reading sits in the dial's middle with the scale's ends under it.
#[component]
pub fn GaugeChart(props: GaugeChartProps) -> impl IntoElement {
    let sweep = dial::SWEEP_DEGREES.to_radians();
    let start = -sweep / 2.0;
    let share = move || (props.value.get() / props.max.get().max(f64::EPSILON)).clamp(0.0, 1.0) as f32;
    let needle = animated_value(start);
    effect(move || animate(&needle, start + sweep * share(), motion::SLOW, motion::OUT));
    let mark = move |i: usize| props.marks.with(|m| m.get(i).cloned().unwrap_or_default());
    let face = dynamic(move || {
        let (side, reading) = dial_side(props.size.get());
        let meter = props.variant.get() == GaugeChartVariant::Meter;
        let ticks = (dial::SWEEP_DEGREES / dial::TICK_DEGREES) as usize;
        let blank = nsh_base::plot::plot()
            .data(nsh_core::element::Rows::from_columns(0, []))
            .interactive(false)
            .accessibility_label(move || Some(props.label.get()))
            .accessibility_value(move || Some(nsh_base::plot::PlotAccessibilityValue { min: Some(0.0), max: Some(props.max.get()), now: Some(props.value.get()), text: Some(format!("{:.1} {}", props.value.get(), props.unit.get()).into()) }))
            .motion(plot_motion())
            .appear_generation(Some(AppearKey::from(0u32)))
            .absolute()
            .inset(space::S0);
        let plate = if meter {
            blank
                .children((0..=ticks).map(move |k| {
                    let at = start + sweep * k as f32 / ticks as f32;
                    let long = k % 3 == 0;
                    nsh_base::plot::arc().start_angle(Radians(at - TICK)).end_angle(Radians(at + TICK)).inner_radius(relative(if long { 0.78 } else { 0.86 })).outer_radius(relative(0.96)).fill_color(move || if at - start >= sweep * REDLINE { color::accent() } else { color::foreground() })
                }))
                .child(nsh_base::plot::arc().start_angle(Radians(start)).end_angle(move || Radians(start + sweep * share())).inner_radius(relative(0.98)).outer_radius(relative(1.0)).fill_color(color::accent))
        } else {
            blank
                .child(nsh_base::plot::arc().start_angle(Radians(start)).end_angle(Radians(start + sweep)).inner_radius(relative(0.78)).fill_color(color::muted))
                .child(nsh_base::plot::arc().start_angle(Radians(start + sweep * REDLINE)).end_angle(Radians(start + sweep)).inner_radius(relative(0.94)).fill_color(color::accent))
                .child(nsh_base::plot::arc().start_angle(Radians(start)).end_angle(move || Radians(start + sweep * share())).inner_radius(relative(0.78)).outer_radius(relative(0.92)).fill_color(color::foreground))
        };
        let hand = view()
            .absolute()
            .left(px(side / 2.0 - stroke::BORDER.0 / 2.0))
            .top(px(side * 0.12))
            .w(stroke::BORDER)
            .h(px(side * 0.38))
            .bg(color::accent)
            .origin_bottom()
            .bind_transform(TransformKind::Rotate, &needle);
        let hub = view().absolute().left(px(side / 2.0 - space::S1.0)).top(px(side / 2.0 - space::S1.0)).size(space::S2).bg(color::foreground);
        view()
            .relative()
            .size(px(side))
            .child(plate)
            .children(meter.then_some(hand))
            .children(meter.then_some(hub))
            .child(
                view()
                    .absolute()
                    .left(space::S0)
                    .right(space::S0)
                    .top(px(side * if meter { 0.58 } else { 0.36 }))
                    .items_center()
                    .child(typeset(text(move || format!("{:.1}", props.value.get())), reading).text_color(color::foreground))
                    .child(typeset(text(props.unit), text::MICRO).uppercase().text_color(color::muted_foreground)),
            )
            .child(
                view()
                    .absolute()
                    .left(px(side * 0.12))
                    .right(px(side * 0.12))
                    .bottom(space::S0)
                    .flex_row()
                    .justify_between()
                    .child(typeset(text(move || mark(0)), text::MICRO).uppercase().text_color(color::muted_foreground))
                    .child(typeset(text(move || mark(1)), text::MICRO).uppercase().text_color(color::muted_foreground)),
            )
    });
    view()
        .gap(space::S2)
        .items_center()
        .child(typeset(text(props.label), text::LABEL).uppercase().text_color(color::muted_foreground))
        .child(face)
}
