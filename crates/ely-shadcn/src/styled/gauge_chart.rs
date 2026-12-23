//! 0228 GaugeChart: one value on a dial from 0 to its limit, the figure in the middle.

use nsh_base::plot::{AppearKey, PlotAccessibilityValue};
use nsh_core::{TransformKind, element::Rows, prelude::*};

use crate::{
    Size,
    motion::spring,
    styled::{
        line_chart::{figure, places, plot_motion},
        text::typeset,
    },
    tokens::{TypeStyle, color, dial, motion, radius, space, stroke, text},
};

/// The look of a [`GaugeChart`]; `arc` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum GaugeChartVariant {
    /// A band filled up to the value.
    #[default]
    Arc,
    /// Ticks lit up to the value, and a needle.
    Meter,
}

/// The props of [`GaugeChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct GaugeChartProps {
    /// The title; screen readers name the gauge by it.
    pub label: Prop<SharedString>,
    /// The value, from 0 to `max`; past it the dial stays full.
    #[prop(default)]
    pub value: Prop<f64>,
    /// The end of the scale.
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// The unit under the value.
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

/// The side of the dial at `size`, the width of its band and the type of the value.
fn face(size: Size) -> (f32, f32, TypeStyle) {
    match size {
        Size::Small => (space::S16.0 * 2.0, space::S2.0, text::STAT),
        Size::Default => (space::S16.0 * 3.0, space::S3.0, text::STAT_LARGE),
        Size::Large => (space::S16.0 * 4.0, space::S4.0, text::DISPLAY),
    }
}

/// The parts of the scale between the ticks of a meter.
const PARTS: usize = 10;

/// Half the angle a tick takes, in radians.
const TICK: f32 = 0.012;

/// The angle of the left end of the dial, from the top; the right end mirrors it.
fn start() -> f32 {
    -dial::SWEEP_DEGREES.to_radians() / 2.0
}

/// `value` where it is a number to read out.
fn finite(value: f64) -> Option<f64> {
    value.is_finite().then_some(value)
}

/// A dial whose band or needle moves on to each new value; the scale's words stand under its ends.
#[component]
pub fn GaugeChart(props: GaugeChartProps) -> impl IntoElement {
    let sweep = dial::SWEEP_DEGREES.to_radians();
    let share = computed(move || {
        let share = props.value.get() / props.max.get();
        if share.is_finite() { share.clamp(0.0, 1.0) as f32 } else { 0.0 }
    });
    let words = move |unit: &str| figure(props.value.get(), places([props.value.get()].into_iter()), unit);
    let turn = animated_value(start().to_degrees());
    effect(move || spring(&turn, (start() + sweep * share.get()).to_degrees(), motion::GENTLE));
    let quiet = |words: Text| typeset(words.number_of_lines(1), text::CAPTION).text_color(color::muted_foreground);
    let dial = dynamic(move || {
        let (side, band, figures) = face(props.size.get());
        let meter = props.variant.get() == GaugeChartVariant::Meter;
        let middle = side / 2.0;
        let arc = move |from: f32| nsh_base::plot::arc().start_angle(Radians(from)).inner_radius(px(middle - band)).outer_radius(px(middle));
        let plot = nsh_base::plot::plot()
            .data(Rows::from_columns(0, []))
            .interactive(false)
            .accessibility_label(move || Some(props.label.get()))
            .accessibility_value(move || Some(PlotAccessibilityValue { min: Some(0.0), max: finite(props.max.get()), now: finite(props.value.get()), text: Some(words(&props.unit.get())) }))
            .motion(plot_motion())
            .appear_generation(Some(AppearKey::from(0u32)))
            .absolute()
            .inset(space::S0);
        let plot = if meter {
            plot.children((0..=PARTS).map(move |k| {
                let part = k as f32 / PARTS as f32;
                let at = start() + sweep * part;
                arc(at - TICK).end_angle(Radians(at + TICK)).fill_color(move || if share.get() >= part { color::chart_1() } else { color::input() })
            }))
        } else {
            plot.child(arc(start()).end_angle(Radians(start() + sweep)).corner_radius(px(band)).fill_color(color::muted))
                .child(arc(start()).end_angle(move || Radians(start() + sweep * share.get())).corner_radius(px(band)).fill_color(color::chart_1))
        };
        let needle = move || {
            let long = middle - band * 2.0;
            let hand = view().absolute().left(px(middle - stroke::BORDER.0)).top(px(middle - long)).w(stroke::LINE).h(px(long)).rounded(radius::FULL).bg(color::foreground);
            hand.origin_bottom().bind_transform(TransformKind::Rotate, &turn)
        };
        let hub = move || {
            let from = px(middle - space::S1_5.0);
            view().absolute().left(from).top(from).size(space::S3).rounded(radius::FULL).bg(color::foreground)
        };
        let value = view()
            .absolute()
            .left(space::S0)
            .right(space::S0)
            .top(px(if meter { middle + space::S4.0 } else { middle - figures.line_height.0 / 2.0 }))
            .items_center()
            .child(typeset(text(move || words("")).number_of_lines(1), if meter { text::STAT } else { figures }).text_color(color::foreground))
            .child(quiet(text(props.unit)));
        // The ends of the dial stand this far from its middle, sideways and down.
        let reach = (middle - band / 2.0) * std::f32::consts::FRAC_1_SQRT_2;
        let end = move |i: usize, x: f32| {
            let word = text(move || props.marks.with(|m| m.get(i).cloned().unwrap_or_default()));
            view().absolute().left(px(x)).top(px(middle + reach + band)).w(space::S0).items_center().child(quiet(word).whitespace_nowrap())
        };
        view().relative().size(px(side)).child(plot).children(meter.then(needle)).children(meter.then(hub)).child(value).child(end(0, middle - reach)).child(end(1, middle + reach))
    });
    view().gap(space::S3).items_center().child(typeset(text(props.label), text::LABEL).text_center().text_color(color::foreground)).child(dial)
}
