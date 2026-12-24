//! 0227 FunnelChart: how many are left at each stage, as bars that shrink from the first one.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::animate,
    styled::{
        chart_legend::{pick, picked_name},
        chart_tooltip::Entry,
        line_chart::{change, chart, figure, places, summary},
        text::{measure, typeset},
    },
    tokens::{color, motion, opacity, radius, size, space, text},
};

/// The look of a [`FunnelChart`]; `centered` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FunnelChartVariant {
    /// Bars around one middle.
    #[default]
    Centered,
    /// Bars from the left, each over the length of the one before, so that the loss shows.
    Steps,
}

/// The props of [`FunnelChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FunnelChartProps {
    /// The title; screen readers name the chart by it.
    pub label: Prop<SharedString>,
    /// The stages' names, first to last.
    #[prop(default)]
    pub stages: Prop<Vec<SharedString>>,
    /// Each stage's value; the shares are of the first one.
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
    /// A stage was picked: its index, or `null` when it was let go.
    #[args(index)]
    Hover(Option<u32>),
}

/// The most room the stages' names take.
const NAMES: f32 = space::S16.0 * 2.0;

/// How far `next` is from `before`, in percent; no number from nothing or from what has no end.
fn gain(before: f64, next: f64) -> f64 {
    if before > 0.0 && before.is_finite() { (next / before - 1.0) * 100.0 } else { f64::NAN }
}

/// How much `part` is of `whole`; nothing without a whole.
fn ratio(part: f64, whole: f64) -> f64 {
    if whole > 0.0 && part.is_finite() { (part / whole).max(0.0) } else { 0.0 }
}

/// Rows of bars that grow in once and then follow their data; a press or Space picks a stage and reads its value and its loss since the stage before.
#[component]
pub fn FunnelChart(props: FunnelChartProps, cx: Scope<FunnelChartEvent>) -> impl IntoElement {
    let picked = signal(None::<u32>);
    let count = computed(move || props.values.with(Vec::len));
    let row = move || picked.get().map(|r| r as usize).filter(|r| *r < count.get());
    let name = move |i: usize| props.stages.with(|s| s.get(i).cloned().unwrap_or_default());
    let value = move |i: usize| props.values.with(|v| v.get(i).copied().unwrap_or(f64::NAN));
    let digits = computed(move || props.values.with(|v| places(v.iter().copied())));
    let worth = move |value: f64, unit: &str| figure(value, digits.get(), unit);
    let share = move |i: usize| ratio(value(i), value(0));
    let reading = move || {
        let unit = props.unit.get();
        match (row(), count.get()) {
            (_, 0) => Entry::default(),
            (Some(0), _) => Entry { mark: None, name: name(0), value: worth(value(0), &unit) },
            (Some(i), _) => Entry { mark: None, name: name(i), value: format!("{} · {}", worth(value(i), &unit), change(gain(value(i - 1), value(i)), 1, "%")).into() },
            (None, count) => Entry { value: format!("{} → {}", worth(value(0), ""), worth(value(count - 1), &unit)).into(), ..Entry::default() },
        }
    };
    let steps = move || props.variant.get() == FunnelChartVariant::Steps;
    let names = computed(move || px(props.stages.with(|s| s.iter().map(|n| measure(n, text::LABEL)).fold(0.0, f32::max)).ceil().min(NAMES)));
    let percent = move |i: usize| figure(if value(0).is_finite() && value(i).is_finite() { (share(i) * 100.0).round() } else { f64::NAN }, 0, "%");
    let shares = computed(move || px((0..count.get()).map(|i| measure(&percent(i), text::LABEL)).fold(space::S10.0, f32::max).ceil()));
    let grown = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
    animate(&grown, 1.0, motion::EMPHASIS, motion::OUT);
    let length = move |i: usize| relative(share(i).min(1.0) as f32);
    let stage = move |i: usize| {
        let on = move || row() == Some(i);
        let before = move || view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(move || length(i.saturating_sub(1))).rounded(radius::SM).bg(color::muted);
        let bar = view()
            .h_full()
            .w(move || length(i))
            .rounded(radius::SM)
            .bg(color::chart_1)
            .opacity(move || if on() || row().is_none() { 1.0 } else { opacity::DISABLED })
            .style_when(steps, |s| s.origin_left())
            .bind_transform(TransformKind::ScaleX, &grown);
        let lane = view().flex_1().h(space::S6).items_center().style_when(steps, |s| s.items_start()).child(when(steps, before)).child(bar);
        let report = move |next: bool| {
            let row = next.then_some(i as u32);
            picked.set(row);
            cx.emit(FunnelChartEvent::Hover(row));
        };
        pick(move || name(i), on, report)
            .w_full()
            .h(touch_height(size::CONTROL))
            .gap(space::S3)
            .child(picked_name(move || name(i), on).w(move || names.get()).flex_shrink_0())
            .child(lane)
            .child(typeset(text(move || percent(i)).number_of_lines(1), text::LABEL).w(move || shares.get()).flex_shrink_0().text_right().tabular_nums())
    };
    let bars = view().child(each(move || (0..count.get()).collect::<Vec<_>>(), |i| *i, move |i, _| stage(i.get_untracked())));
    chart(summary(props.label, reading), bars)
}
