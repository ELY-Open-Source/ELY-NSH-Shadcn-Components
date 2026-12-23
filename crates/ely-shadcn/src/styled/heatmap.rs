//! 0219 Heatmap: a grid of cells whose ink density is the value, swept in along the diagonal (reference image 1 dot matrix, image 8 grid).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::{touch_height, touch_slop},
    motion::state_transition,
    styled::{line_chart::{chart_header, reading}, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`Heatmap`]; `cells` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum HeatmapVariant {
    /// Square cells filled by density.
    #[default]
    Cells,
    /// A dot matrix: each dot grows with its value.
    Dots,
}

/// The props of [`Heatmap`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HeatmapProps {
    /// The caption; screen readers name the grid by it.
    pub label: Prop<SharedString>,
    /// The row names.
    #[prop(default)]
    pub rows: Prop<Vec<SharedString>>,
    /// The column names.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// The values, one list per row.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The legend's two ends: low and high.
    #[prop(default)]
    pub legend: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<HeatmapVariant>,
}

/// What a [`Heatmap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HeatmapEvent {
    /// A cell was picked: its row times the column count plus its column.
    #[args(index)]
    Select(u32),
}

/// Steps of the legend ramp.
const RAMP: usize = 6;

/// The lightest ink a cell takes.
const FLOOR: f32 = 0.08;

/// A heatmap: cells fade in from the top left corner along the diagonal; a press or Space picks one, framed in vermilion, its value in the readout.
#[component]
pub fn Heatmap(props: HeatmapProps, cx: Scope<HeatmapEvent>) -> impl IntoElement {
    let picked = signal(None::<(usize, usize)>);
    let extent = computed(move || props.values.with(|v| v.iter().flatten().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| (lo.min(*x), hi.max(*x)))));
    let value = move |r: usize, c: usize| props.values.with(|v| v.get(r).and_then(|row| row.get(c)).copied().unwrap_or(f64::NAN));
    let density = move |r: usize, c: usize| {
        let (lo, hi) = extent.get();
        let t = if hi > lo { ((value(r, c) - lo) / (hi - lo)) as f32 } else { 1.0 };
        FLOOR + (1.0 - FLOOR) * t.clamp(0.0, 1.0)
    };
    let name = |names: Prop<Vec<SharedString>>, i: usize| names.with(|n| n.get(i).cloned().unwrap_or_default());
    let readout = dynamic(move || {
        view().flex_row().items_center().gap(space::S2).children(picked.get().map(|(r, c)| {
            view()
                .flex_row()
                .items_center()
                .gap(space::S1)
                .child(typeset(text(format!("{} · {}", name(props.rows, r), name(props.columns, c))), text::MICRO).uppercase().text_color(color::muted_foreground))
                .child(typeset(text(reading(value(r, c), "")), text::LABEL).text_color(color::foreground))
        }))
    });
    let grid = dynamic(move || {
        let dots = props.variant.get() == HeatmapVariant::Dots;
        let (height, width) = (props.rows.with(Vec::len), props.columns.with(Vec::len));
        let head = view().flex_row().gap(space::S1).child(view().w(space::S9)).children((0..width).map(|c| typeset(text(name(props.columns, c)), text::MICRO).uppercase().flex_1().text_center().number_of_lines(1).text_color(color::muted_foreground)));
        view().gap(space::S1).child(head).children((0..height).map(move |r| {
            view().flex_row().items_center().gap(space::S1).child(typeset(text(name(props.rows, r)), text::MICRO).uppercase().w(space::S9).number_of_lines(1).text_color(color::muted_foreground)).children((0..width).map(move |c| {
                let on = move || picked.get() == Some((r, c));
                let shown = animated_value(1.0);
                if !reduce_motion() {
                    shown.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::SLOW).delay(motion::FAST / 2.0 * (r + c) as f32).easing(motion::OUT));
                }
                let dab = view().bg(color::chart_1).rounded(if dots { radius::PILL } else { radius::NONE });
                let fill = if dots {
                    dab.size(space::S4).bind_transform(TransformKind::Scale, &shown.interpolate(&[0.0, 1.0], &[0.0, density(r, c).sqrt()]))
                } else {
                    dab.absolute().inset(space::S0).opacity(move || density(r, c)).bind_transform(TransformKind::ScaleY, &shown)
                };
                state_transition(nsh_base::toggle())
                    .pressed(move || on())
                    .accessibility_label(move || Some(SharedString::from(format!("{} {} {}", name(props.rows, r), name(props.columns, c), reading(value(r, c), "")))))
                    .on_change(move |_: &bool| {
                        picked.set(Some((r, c)));
                        cx.emit(HeatmapEvent::Select((r * width + c) as u32));
                    })
                    .hit_slop(touch_slop(nsh_core::Size::new(space::S5, space::S5)))
                    .relative()
                    .flex_1()
                    .h(touch_height(space::S5))
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .rounded(radius::NONE)
                    .border(stroke::BORDER)
                    .border_color(move || if on() { color::accent() } else { AdaptiveColor::TRANSPARENT })
                    .focus_visible(|s| s.border_color(color::ring))
                    .bg(color::card)
                    .child(fill)
            }))
        }))
    });
    let legend = view()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .child(typeset(text(move || name(props.legend, 0)), text::MICRO).uppercase().text_color(color::muted_foreground))
        .child(view().flex_row().border(stroke::HAIRLINE).border_color(color::border).children((0..RAMP).map(|i| view().w(space::S4).h(space::S2).bg(color::chart_1).opacity(FLOOR + (1.0 - FLOOR) * i as f32 / (RAMP - 1) as f32))))
        .child(typeset(text(move || name(props.legend, 1)), text::MICRO).uppercase().text_color(color::muted_foreground));
    view()
        .role(AccessibilityRole::Grid)
        .label(props.label)
        .gap(space::S2)
        .flex_shrink(1.0)
        .min_h(auto())
        .max_w(relative(1.0))
        .child(chart_header(props.label, readout))
        .child(grid)
        .child(legend)
        .min_w(size::CONTROL * 6.0)
}
