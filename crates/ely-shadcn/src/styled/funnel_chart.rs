//! 0227 FunnelChart: stages as bars narrowing by their values, each with its share of the first stage (reference image 10 TANKLEVEL, image 5 signal chain).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::{touch_height, touch_slop},
    motion::state_transition,
    styled::{
        line_chart::{chart_header, ink, reading},
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`FunnelChart`]; `centered` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FunnelChartVariant {
    /// Bars centered on one axis.
    #[default]
    Centered,
    /// Bars from the left edge, the stage before drawn as a hairline ghost to show the drop.
    Steps,
}

/// The props of [`FunnelChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FunnelChartProps {
    /// The caption; screen readers name the chart by it.
    pub label: Prop<SharedString>,
    /// The stage names, first to last.
    #[prop(default)]
    pub stages: Prop<Vec<SharedString>>,
    /// Each stage's value.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// The unit after each value.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FunnelChartVariant>,
}

/// What a [`FunnelChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FunnelChartEvent {
    /// A stage was picked; `null` when it was let go.
    #[args(index)]
    Hover(Option<u32>),
}

/// A funnel: the bars grow out stage by stage; a press or Space picks a stage, framing it in vermilion and reading its value and the drop from the stage before.
#[component]
pub fn FunnelChart(props: FunnelChartProps, cx: Scope<FunnelChartEvent>) -> impl IntoElement {
    let picked = signal(None::<u32>);
    let value = move |i: usize| props.values.with(|v| v.get(i).copied().unwrap_or(0.0));
    let first = computed(move || props.values.with(|v| v.first().copied().unwrap_or(0.0)).max(f64::EPSILON));
    let share = move |i: usize| (value(i) / first.get()) as f32;
    let readout = dynamic(move || {
        view().flex_row().items_center().gap(space::S2).children(picked.get().map(|i| {
            let i = i as usize;
            let drop = if i == 0 { 0.0 } else { (1.0 - value(i) / value(i - 1).max(f64::EPSILON)) * 100.0 };
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(typeset(text(props.stages.with(|s| s.get(i).cloned().unwrap_or_default())), text::MICRO).uppercase().text_color(color::muted_foreground))
                .child(typeset(text(reading(value(i), &props.unit.get())), text::LABEL).text_color(color::foreground))
                .child(typeset(text(format!("−{drop:.1}%")), text::LABEL).text_color(color::accent))
        }))
    });
    let bars = dynamic(move || {
        let steps = props.variant.get() == FunnelChartVariant::Steps;
        view().gap(space::S1).children((0..props.values.with(Vec::len)).map(|i| {
            let on = move || picked.get() == Some(i as u32);
            let grow = animated_value(1.0);
            if !reduce_motion() {
                grow.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::SLOW).delay(motion::FAST * i as f32).easing(motion::OUT));
            }
            let bar = view().h_full().w(move || relative(share(i))).bg(move || ink(i)).bind_transform(TransformKind::ScaleX, &grow);
            let track = view().relative().flex_1().h(space::S5).justify_center();
            let lane = if steps {
                let ghost = view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(move || relative(if i == 0 { share(0) } else { share(i - 1) })).border(stroke::HAIRLINE).border_color(color::border);
                track.items_start().child(ghost).child(bar.origin_left())
            } else {
                track.items_center().child(bar)
            };
            state_transition(nsh_base::toggle())
                .pressed(move || on())
                .accessibility_label(move || Some(props.stages.with(|s| s.get(i).cloned().unwrap_or_default())))
                .on_change(move |next: &bool| {
                    let row = next.then_some(i as u32);
                    picked.set(row);
                    cx.emit(FunnelChartEvent::Hover(row));
                })
                .hit_slop(touch_slop(nsh_core::Size::new(space::S9 * 4.0, space::S5)))
                .flex_row()
                .items_center()
                .gap(space::S2)
                .min_h(touch_height(size::CONTROL))
                .px(space::S1)
                .rounded(radius::NONE)
                .border(stroke::HAIRLINE)
                .border_color(move || if on() { color::accent() } else { AdaptiveColor::TRANSPARENT })
                .focus_visible(|s| s.border_color(color::ring))
                .child(typeset(text(move || props.stages.with(|s| s.get(i).cloned().unwrap_or_default())), text::MICRO).uppercase().w(space::S9 * 1.25).number_of_lines(1).text_color(color::muted_foreground))
                .child(lane)
                .child(typeset(text(move || format!("{:.0}%", share(i) * 100.0)), text::LABEL).w(space::S7).text_right().text_color(color::foreground))
        }))
    });
    view()
        .gap(space::S2)
        .flex_shrink(1.0)
        .min_h(auto())
        .max_w(relative(1.0))
        .child(chart_header(props.label, readout))
        .child(bars)
}
