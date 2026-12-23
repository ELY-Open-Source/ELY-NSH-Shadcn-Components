//! 0215 PieChart: shares of a whole as slices, beside a list of their names, values and shares.

use nsh_base::plot::{AppearKey, PlotAccessibilityValue, SliceClass};
use nsh_core::{AccessibilityValue, prelude::*};

use crate::{
    adaptive::{touch_height, touch_min},
    styled::{
        chart_legend::{Mark, key, pick, picked_name, series_class},
        line_chart::{HEIGHT, chart, field, figure, header, places, plot_motion, rows},
        look::ringed,
        text::typeset,
    },
    tokens::{color, opacity, radius, size, space, stroke, text},
};

/// The look of a [`PieChart`]; `pie` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PieChartVariant {
    /// Whole slices.
    #[default]
    Pie,
    /// Alias 0216 DonutChart: a ring around the total, or around the share of the slice picked.
    Donut,
}

/// The props of [`PieChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PieChartProps {
    /// The title; screen readers name the chart by it.
    pub label: Prop<SharedString>,
    /// The slices' names; their order gives them their colors.
    #[prop(default)]
    pub slices: Prop<Vec<SharedString>>,
    /// Each slice's value; one of 0 or less has no slice.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// The unit after each value.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The word under the total in a donut's hole.
    #[prop(default)]
    pub total: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PieChartVariant>,
}

/// What a [`PieChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PieChartEvent {
    /// Another slice is under the pointer or picked in the list: its index, or `null` when none is.
    #[args(index)]
    Hover(Option<u32>),
}

/// The hole of a donut, as a share of its radius.
const HOLE: f32 = 0.64;

/// How much of a donut's width the word in its hole takes at most.
const WORD: f32 = 0.5;

/// The least width of the list beside the slices.
const LIST: Points = Points(space::S16.0 * 3.0);

/// A share of a whole in percent, to one decimal.
fn percent(share: f64) -> SharedString {
    figure(share * 100.0, 1, "%")
}

/// Slices that sweep in once and then follow their data; the one under the pointer, or picked in the list by touch or keys, grows and the others step back.
#[component]
pub fn PieChart(props: PieChartProps, cx: Scope<PieChartEvent>) -> impl IntoElement {
    let picked = signal(None::<u32>);
    let report = move |row: Option<u32>| {
        picked.set(row);
        cx.emit(PieChartEvent::Hover(row));
    };
    let count = computed(move || props.values.with(Vec::len));
    let row = move || picked.get().map(|r| r as usize).filter(|r| *r < count.get());
    let value = move |i: usize| props.values.with(|v| v.get(i).copied().unwrap_or(f64::NAN));
    let whole = computed(move || props.values.with(|v| v.iter().filter(|v| **v > 0.0 && v.is_finite()).sum::<f64>()));
    let share = move |i: usize| if whole.get() > 0.0 { value(i).max(0.0) / whole.get() } else { 0.0 };
    let digits = computed(move || props.values.with(|v| places(v.iter().copied())));
    let name = move |i: usize| props.slices.with(|s| s.get(i).cloned().unwrap_or_default());
    let worth = move |value: f64| figure(value, digits.get(), &props.unit.get());
    let donut = move || props.variant.get() == PieChartVariant::Donut;
    let hole = move || {
        let word = move || row().map_or_else(|| props.total.get(), name);
        let figure = move || row().map_or_else(|| worth(whole.get()), |i| percent(share(i)));
        view()
            .absolute()
            .inset(space::S0)
            .items_center()
            .justify_center()
            .pointer_events(PointerEvents::None)
            .child(typeset(text(figure).number_of_lines(1), text::STAT).text_color(color::foreground))
            .child(typeset(text(word).number_of_lines(1), text::CAPTION).max_w(HEIGHT * WORD).text_color(color::muted_foreground))
    };
    let slices = nsh_base::plot::pie()
        .value(field(0))
        .inner_radius(move || DefiniteLength::from(relative(if donut() { HOLE } else { 0.0 })))
        .slice_class(Some(SliceClass::from_fn(|i| series_class(i, 1.0))))
        .hover_lift(space::S1)
        .hover_dim(Percentage(opacity::DISABLED))
        .stroke_color(color::background)
        .stroke_width(stroke::LINE);
    let disc = view()
        .relative()
        .child(
            nsh_base::plot::plot()
                .data(move || props.values.with(|v| rows(std::slice::from_ref(v))))
                .accessibility_label(move || Some(props.label.get()))
                .accessibility_value(move || {
                    let words = row().map(|i| format!("{} {}, {}", name(i), worth(value(i)), percent(share(i))).into());
                    Some(PlotAccessibilityValue { text: words, ..PlotAccessibilityValue::default() })
                })
                .motion(plot_motion())
                .appear_generation(Some(AppearKey::from(0u32)))
                .size(HEIGHT)
                .rounded(radius::FULL)
                .focus_visible(ringed)
                .on_hover_change(move |index: &Option<u32>| report(*index))
                .child(slices),
        )
        .child(when(donut, hole));
    let line = move |i: usize| {
        let on = move || row() == Some(i);
        pick(move || name(i), on, move |next| report(next.then_some(i as u32)))
            .accessibility_value(move || Some(AccessibilityValue { text: Some(format!("{}, {}", worth(value(i)), percent(share(i))).into()), ..AccessibilityValue::default() }))
            .h(touch_height(size::CONTROL_SMALL))
            .min_w(touch_min())
            .child(key(i, Mark::Swatch))
            .child(picked_name(move || name(i), on).flex_1())
            .child(typeset(text(move || worth(value(i))).number_of_lines(1), text::BODY).tabular_nums().text_color(color::muted_foreground))
            .child(typeset(text(move || percent(share(i))).number_of_lines(1), text::LABEL).tabular_nums().text_right().min_w(space::S12))
    };
    let list = view().flex_1().min_w(LIST).child(each(move || (0..count.get()).collect::<Vec<_>>(), |i| *i, move |i, _| line(i.get_untracked())));
    chart(header(props.label, Vec::new), view().flex_row().flex_wrap().items_center().justify_center().gap(space::S6).child(disc).child(list))
}
