//! 0221 Sparkline: the course of a value small enough for a table row, with its latest figure and how far it moved.

use nsh_base::plot::{AppearKey, BandScale, BarCornerRadii, Curve, DotRadius, Scale};
use nsh_core::{element::StyleRefinement, prelude::*};

use crate::{
    Size,
    styled::{
        chart_legend::WASH,
        line_chart::{change, field, figure, places, plot_motion, rows},
        text::typeset,
    },
    tokens::{color, opacity, space, stroke, text},
};

/// The look of a [`Sparkline`]; `line` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SparklineVariant {
    /// A line that ends in a dot.
    #[default]
    Line,
    /// A bar per value, the latest at full strength.
    Bars,
}

/// The props of [`Sparkline`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SparklineProps {
    /// The name before the line; screen readers name the line by it.
    pub label: Prop<SharedString>,
    /// The values, oldest first.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// The unit after the latest value.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SparklineVariant>,
    /// The line's box: 64 by 16, 128 by 32 or 192 by 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The height of the line at `size`; it is four times as wide.
fn tall(size: Size) -> Points {
    match size {
        Size::Small => space::S4,
        Size::Default => space::S8,
        Size::Large => space::S12,
    }
}

/// A line that draws in once and then follows its values; given a width, the names take what the figures leave, so that rows line up.
#[component]
pub fn Sparkline(props: SparklineProps) -> impl IntoElement {
    let bars = move || props.variant.get() == SparklineVariant::Bars;
    let digits = computed(move || props.values.with(|v| places(v.iter().copied())));
    let latest = move || props.values.with(|v| v.last().copied().unwrap_or(f64::NAN));
    let moved = move || {
        let by = props.values.with(|v| v.last().zip(v.first()).map(|(last, first)| last - first)).filter(|by| by.is_finite());
        by.map(|by| change(by, digits.get(), "")).unwrap_or_default()
    };
    let columns = move || {
        props.values.with(|v| {
            let last = v.len().saturating_sub(1);
            let part = |keep: &dyn Fn(usize) -> bool| v.iter().enumerate().map(|(i, x)| if keep(i) { *x } else { f64::NAN }).collect::<Vec<_>>();
            rows(&[v.clone(), part(&|i| i < last), part(&|i| i == last)])
        })
    };
    let mut band = BandScale::default();
    band.padding_inner = Percentage(0.25);
    let marks = move |bars: bool| {
        let layer = view().absolute().inset(space::S0);
        if bars {
            let bar = |of: usize, strength: f32| nsh_base::plot::bar().value(field(of)).stack(Some(SharedString::from("all"))).corner_radii(BarCornerRadii::all(stroke::BORDER)).fill_color(move || color::chart_1().opacity(strength));
            return layer.child(bar(1, opacity::DISABLED)).child(bar(2, 1.0));
        }
        let wash = nsh_base::plot::area()
            .y1(field(0))
            .curve(Curve::Linear)
            .background_style(|s: StyleRefinement| s.bg_linear_to_b().gradient_from(|| color::chart_1().opacity(WASH)).gradient_to(|| color::chart_1().opacity(opacity::CHOSEN)));
        layer
            .child(wash)
            .child(nsh_base::plot::line().y(field(0)).curve(Curve::Linear).stroke_color(color::chart_1).stroke_width(stroke::BORDER * 1.5))
            .child(nsh_base::plot::dot().value(field(2)).r(DotRadius::Points(stroke::RING)).fill_color(color::chart_1).stroke_color(color::background).stroke_width(stroke::BORDER))
    };
    let line = nsh_base::plot::plot()
        .data(columns)
        .x_scale(move || Some(if bars() { Scale::Band(band.clone()) } else { Scale::default() }))
        .interactive(false)
        .accessibility_label(move || Some(props.label.get()))
        .motion(plot_motion())
        .appear_generation(Some(AppearKey::from(0u32)))
        .w(move || tall(props.size.get()) * 4.0)
        .h(move || tall(props.size.get()))
        .flex_shrink_0()
        .child(each(move || vec![bars()], |b| *b, move |b, _| marks(b.get_untracked())));
    let words = |words: Text| words.number_of_lines(1).tabular_nums();
    view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap_x(space::S3)
        .gap_y(space::S1)
        .flex_shrink(1.0)
        .child(typeset(text(props.label).number_of_lines(1), text::BODY).flex_grow(1.0).flex_shrink(1.0).text_color(color::foreground))
        .child(line)
        .child(typeset(words(text(move || figure(latest(), digits.get(), &props.unit.get()))), text::LABEL).min_w(space::S16).text_right().text_color(color::foreground))
        .child(typeset(words(text(moved)), text::CAPTION).min_w(space::S8).text_right().text_color(color::muted_foreground))
}
