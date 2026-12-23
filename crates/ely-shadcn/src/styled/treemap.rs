//! 0225 Treemap: parts of a whole as tiles, each as large as its value.

use nsh_base::plot::{AppearKey, BarCornerRadii, PlotAccessibilityValue, RowClass, TreemapPadding, TreemapValueLabel};
use nsh_core::{
    element::{RowText, StyleRefinement},
    prelude::*,
};

use crate::{
    adaptive::{touch_height, touch_min},
    styled::{
        chart_legend::{Mark, WASH, key, pick, picked_name, series_class},
        chart_tooltip::Entry,
        line_chart::{HEIGHT, chart, field, figure, places, plot_motion, rows, summary},
        look::ringed,
        text::{measure, typeset},
    },
    tokens::{color, opacity, radius, size, space, stroke, text},
};

/// The look of a [`Treemap`]; `tiles` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TreemapVariant {
    /// Tiles washed in the colors of their marks.
    #[default]
    Tiles,
    /// Bordered tiles without a fill.
    Outline,
}

/// The props of [`Treemap`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TreemapProps {
    /// The title; screen readers name the chart by it.
    pub label: Prop<SharedString>,
    /// The parts' names; their order gives them their colors.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// Each part's value; one of 0 or less has no tile.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// The unit after each value.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TreemapVariant>,
}

/// What a [`Treemap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TreemapEvent {
    /// Another tile is under the pointer, the arrow keys, or picked by its name: its index, or `null` when none is.
    #[args(index)]
    Hover(Option<u32>),
}

/// Tiles that open once, the largest first, and then follow their data; the one under the pointer or the arrow keys, or picked by its name below, reads its value and share.
#[component]
pub fn Treemap(props: TreemapProps, cx: Scope<TreemapEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let wide = signal(0.0_f32);
    let report = move |row: Option<u32>| {
        hovered.set(row);
        cx.emit(TreemapEvent::Hover(row));
    };
    let count = computed(move || props.values.with(Vec::len));
    let row = move || hovered.get().map(|r| r as usize).filter(|r| *r < count.get());
    let name = move |i: usize| props.items.with(|n| n.get(i).cloned().unwrap_or_default());
    let value = move |i: usize| props.values.with(|v| v.get(i).copied().unwrap_or(f64::NAN));
    let digits = computed(move || props.values.with(|v| places(v.iter().copied())));
    let whole = computed(move || props.values.with(|v| v.iter().filter(|v| **v > 0.0 && v.is_finite()).sum::<f64>()));
    let share = move |i: usize| if whole.get() > 0.0 { value(i).max(0.0) / whole.get() } else { 0.0 };
    let worth = move |value: f64| figure(value, digits.get(), &props.unit.get());
    let reading = computed(move || match row() {
        Some(i) => Entry { mark: None, name: name(i), value: format!("{} · {}", worth(value(i)), figure(share(i) * 100.0, 1, "%")).into() },
        None => Entry { value: worth(whole.get()), ..Entry::default() },
    });
    // A tile is about as wide as it is tall; a name longer than that is left to the list below.
    let fits = move |i: usize| measure(&name(i), text::LABEL) + space::S2.0 * 2.0 <= (share(i) as f32 * wide.get() * HEIGHT.0).sqrt();
    let outline = move || props.variant.get() == TreemapVariant::Outline;
    let tiles = nsh_base::plot::treemap()
        .value(field(0))
        .padding_inner(TreemapPadding::from(space::S0_5))
        .corner_radii(BarCornerRadii::all(radius::SM))
        .leaf_class(move || Some(if outline() { RowClass::All("fill-transparent stroke-border".into()) } else { RowClass::from_fn(|i| series_class(i, WASH)) }))
        .leaf_style(|s: StyleRefinement| s.stroke_width(stroke::BORDER))
        .label(RowText::from_fn(move |i| if fits(i) { name(i) } else { SharedString::default() }))
        .value_label(TreemapValueLabel::from_fn(move |_, v| worth(v)))
        .label_style(|s: StyleRefinement| typeset(s, text::LABEL).p(space::S2).text_color(color::foreground))
        .value_label_style(|s: StyleRefinement| typeset(s, text::CAPTION).tabular_nums().text_color(color::muted_foreground))
        .stagger(Percentage(0.5))
        .inactive_opacity(Some(Percentage(opacity::DISABLED)))
        .hover_style(|s: StyleRefinement| s.rounded(radius::SM).border(stroke::BORDER).border_color(color::primary));
    let map = nsh_base::plot::plot()
        .data(move || props.values.with(|v| rows(std::slice::from_ref(v))))
        .accessibility_label(move || Some(props.label.get()))
        .accessibility_value(move || Some(PlotAccessibilityValue { text: row().map(|_| reading.with(Entry::spoken)), ..PlotAccessibilityValue::default() }))
        .motion(plot_motion())
        .appear_generation(Some(AppearKey::from(0u32)))
        .w_full()
        .h(HEIGHT)
        .rounded(radius::SM)
        .focus_visible(ringed)
        .on_hover_change(move |index: &Option<u32>| report(*index))
        .child(tiles);
    let part = move |i: usize| {
        let on = move || row() == Some(i);
        pick(move || name(i), on, move |next| report(next.then_some(i as u32)))
            .h(touch_height(size::CONTROL_SMALL))
            .min_w(touch_min())
            .max_w(relative(1.0))
            .child(key(i, Mark::Swatch))
            .child(picked_name(move || name(i), on).flex_shrink(1.0))
    };
    let list = view().flex_row().flex_wrap().gap_x(space::S1).child(each(move || (0..count.get()).filter(|i| !name(*i).is_empty()).collect::<Vec<_>>(), |i| *i, move |i, _| part(i.get_untracked())));
    let map = view().on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0)).child(map);
    chart(summary(props.label, move || reading.get()), view().gap(space::S2).child(map).child(list))
}
