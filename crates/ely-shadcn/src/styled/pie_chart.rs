//! 0215 PieChart: slices cut by card-colored rules, a legend of shares beside them (reference image 4 dial sectors, image 2 swatch keys).

use nsh_base::plot::{AppearKey, SliceClass};
use nsh_core::{element::RowAccessor, prelude::*};

use crate::{
    adaptive::{touch_height, touch_slop},
    motion::state_transition,
    styled::{
        line_chart::{HEIGHT, fill_class, ink, plot_motion, reading, rows},
        text::typeset,
    },
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`PieChart`]; `pie` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PieChartVariant {
    /// Whole slices.
    #[default]
    Pie,
    /// Alias 0216 DonutChart: a ring with the total or the picked share in its hole.
    Donut,
}

/// The props of [`PieChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PieChartProps {
    /// The caption; screen readers name the chart by it.
    pub label: Prop<SharedString>,
    /// The slice names.
    #[prop(default)]
    pub slices: Prop<Vec<SharedString>>,
    /// Each slice's value.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// The unit after the total.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The word over the total in a donut's hole.
    #[prop(default)]
    pub total: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PieChartVariant>,
}

/// What a [`PieChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PieChartEvent {
    /// Another slice is under the pointer or picked in the legend; `null` when none.
    #[args(index)]
    Hover(Option<u32>),
}

/// A pie whose slice under the pointer lifts out; a legend row picks a slice by touch or keys, and the donut's hole reads the share.
#[component]
pub fn PieChart(props: PieChartProps, cx: Scope<PieChartEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let report = move |row: Option<u32>| {
        hovered.set(row);
        cx.emit(PieChartEvent::Hover(row));
    };
    let sum = computed(move || props.values.with(|v| v.iter().sum::<f64>()));
    let share = move |i: usize| props.values.with(|v| v.get(i).copied().unwrap_or(0.0)) / sum.get().max(f64::EPSILON) * 100.0;
    let name = move |i: usize| props.slices.with(|s| s.get(i).cloned().unwrap_or_default());
    let donut = move || props.variant.get() == PieChartVariant::Donut;
    let disc = dynamic(move || {
        let ring = donut();
        let hole = view()
            .absolute()
            .inset(space::S0)
            .items_center()
            .justify_center()
            .pointer_events(PointerEvents::None)
            .child(typeset(text(move || hovered.get().map_or(props.total.get(), |i| name(i as usize))), text::MICRO).uppercase().text_color(color::muted_foreground))
            .child(typeset(text(move || hovered.get().map_or(reading(sum.get(), &props.unit.get()), |i| format!("{:.1}%", share(i as usize)))), text::TITLE).text_color(color::foreground));
        view().relative().child(nsh_base::plot::plot()
            .data(move || props.values.with(|v| rows(&[v.clone()])))
            .accessibility_label(move || Some(props.label.get()))
            .motion(plot_motion())
            .appear_generation(Some(AppearKey::from(0u32)))
            .size(HEIGHT)
            .on_hover_change(move |index: &Option<u32>| report(*index))
            .child(
                nsh_base::plot::pie()
                    .value(RowAccessor::key("s0"))
                    .inner_radius(relative(if ring { 0.62 } else { 0.0 }))
                    .slice_class(Some(SliceClass::from_fn(fill_class)))
                    .hover_lift(space::S2)
                    .hover_dim(Percentage(0.4))
                    .stroke_color(color::card)
                    .stroke_width(stroke::BORDER),
            ))
            .children(ring.then_some(hole))
    });
    let legend = dynamic(move || {
        view().gap(space::S1).children((0..props.values.with(Vec::len)).map(|i| {
            let on = move || hovered.get() == Some(i as u32);
            state_transition(nsh_base::toggle())
                .pressed(move || on())
                .accessibility_label(move || Some(name(i)))
                .on_change(move |next: &bool| report(next.then_some(i as u32)))
                .hit_slop(touch_slop(nsh_core::Size::new(space::S9 * 2.0, size::CONTROL_SMALL)))
                .flex_row()
                .items_center()
                .gap(space::S2)
                .min_h(touch_height(size::CONTROL_SMALL))
                .px(space::S2)
                .rounded(radius::NONE)
                .border(stroke::HAIRLINE)
                .border_color(move || if on() { color::accent() } else { AdaptiveColor::TRANSPARENT })
                .child(view().size(space::S2).rounded(radius::NONE).bg(move || ink(i)))
                .child(typeset(text(move || name(i)), text::MICRO).uppercase().flex_1().text_color(color::muted_foreground))
                .child(typeset(text(move || format!("{:.1}%", share(i))), text::LABEL).text_color(color::foreground))
        }))
    });
    view()
        .gap(space::S2)
        .flex_shrink(1.0)
        .min_h(auto())
        .max_w(relative(1.0))
        .child(typeset(text(props.label), text::LABEL).uppercase().text_color(color::muted_foreground))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(space::S5)
                .child(disc)
                .child(view().flex_1().min_w(space::S9 * 2.0).child(legend)),
        )
}
