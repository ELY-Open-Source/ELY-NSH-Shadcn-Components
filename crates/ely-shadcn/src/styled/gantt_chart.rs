//! 0162 GanttChart: tasks as bars on a day scale with a today rule (reference image 5 sequencer lanes, image 8 time grid).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`GanttChart`]; `bars` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum GanttChartVariant {
    /// Solid ink bars on a framed grid.
    #[default]
    Bars,
    /// Outlined bars on an open grid with a rule per day.
    Ruled,
}

/// The props of [`GanttChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct GanttChartProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The task names, one row each.
    #[prop(default)]
    pub tasks: Prop<Vec<SharedString>>,
    /// Each task's first day, from 1.
    #[prop(default)]
    pub starts: Prop<Vec<u32>>,
    /// Each task's length in days.
    #[prop(default)]
    pub durations: Prop<Vec<u32>>,
    /// The day the today rule stands on; 0 draws none.
    #[prop(default)]
    pub today: Prop<u32>,
    /// The today tag and the day scale's text; `{n}` is the day.
    #[prop(default)]
    pub marks: Prop<Vec<SharedString>>,
    /// What screen readers hear on a bar; `{task}`, `{start}` and `{end}` fill in.
    #[prop(default)]
    pub bar: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<GanttChartVariant>,
}

/// What a [`GanttChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GanttChartEvent {
    /// A bar was pressed: its task.
    Select(u32),
}

/// The width of a day.
const DAY: f32 = space::S6.0;
/// Days between scale labels.
const EVERY: u32 = 5;

/// A schedule: bars draw out from their start one after another, a pressed bar turns vermilion.
#[component]
pub fn GanttChart(props: GanttChartProps, cx: Scope<GanttChartEvent>) -> impl IntoElement {
    let selected = signal(None::<usize>);
    let ruled = move || props.variant.get() == GanttChartVariant::Ruled;
    let start = move |i: usize| props.starts.with(|s| s.get(i).copied().unwrap_or(1)).max(1);
    let length = move |i: usize| props.durations.with(|d| d.get(i).copied().unwrap_or(1)).max(1);
    let span = move || (0..props.tasks.with(Vec::len)).map(|i| start(i) + length(i) - 1).max().unwrap_or(0).max(props.today.get());
    let mark = move |at: usize| props.marks.with(|m| m.get(at).cloned().unwrap_or_default());
    let row_height = touch_height(size::CONTROL);
    let name = move |i: usize| props.tasks.with(|t| t.get(i).cloned().unwrap_or_default());
    let lane = move |i: usize| {
        let on = move || selected.get() == Some(i);
        let grow = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
        if !reduce_motion() {
            grow.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::SLOW).delay(motion::FAST * i as f32).easing(motion::OUT));
        }
        let glow = animated_value(0.0);
        effect(move || animate(&glow, if on() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
        view()
            .relative()
            .h(row_height)
            .border_b(stroke::HAIRLINE)
            .border_color(color::border)
            .child(
                state_transition(nsh_base::button())
                    .accessibility_label(move || {
                        let end = start(i) + length(i) - 1;
                        Some(props.bar.with(|b| b.replace("{task}", &name(i)).replace("{start}", &start(i).to_string()).replace("{end}", &end.to_string())).into())
                    })
                    .on_press(move || {
                        selected.set(Some(i));
                        cx.emit(GanttChartEvent::Select(i as u32));
                    })
                    .absolute()
                    .top(space::S2)
                    .bottom(space::S2)
                    .left(move || Length::from(px(DAY * (start(i) - 1) as f32)))
                    .w(move || Length::from(px(DAY * length(i) as f32)))
                    .rounded(radius::KEY)
                    .border(stroke::BORDER)
                    .border_color(move || if on() { color::accent() } else { color::foreground() })
                    .bg(move || if ruled() { color::card() } else { color::foreground() })
                    .origin_left()
                    .bind_transform(TransformKind::ScaleX, &grow)
                    .focus_visible(|s| s.border_color(color::ring))
                    .child(view().absolute().inset(space::S0).bg(color::accent).bind_opacity(&glow)),
            )
    };
    let scale = move || {
        view().flex_row().h(size::CONTROL_SMALL).border_b(stroke::BORDER).border_color(color::foreground).children((1..=span()).map(move |d| {
            view()
                .w(Length::from(px(DAY)))
                .h_full()
                .border_l(stroke::HAIRLINE)
                .border_color(move || if d % EVERY == 1 || ruled() { color::border() } else { AdaptiveColor::TRANSPARENT })
                .child(typeset(text(mark(1).replace("{n}", &d.to_string())), text::MICRO).absolute().left(space::S1).whitespace_nowrap().text_color(color::muted_foreground).style_when(move || d % EVERY != 1, |s| s.hidden()))
        }))
    };
    let today = view()
        .absolute()
        .top(space::S0)
        .bottom(space::S0)
        .left(move || Length::from(px(DAY * (props.today.get().max(1) - 1) as f32 + DAY / 2.0)))
        .w(stroke::BORDER)
        .bg(color::accent)
        .style_when(move || props.today.get() == 0, |s| s.hidden())
        .child(typeset(text(move || mark(0)), text::MICRO).absolute().whitespace_nowrap().top(space::S0).left(stroke::BORDER).px(space::S1).bg(color::accent).text_color(color::accent_foreground));
    let names = view()
        .w(size::CONTROL * 4.0)
        .flex_shrink(0.0)
        .border_r(stroke::BORDER)
        .border_color(color::foreground)
        .child(view().h(size::CONTROL_SMALL).border_b(stroke::BORDER).border_color(color::foreground))
        .child(dynamic(move || {
            view().children((0..props.tasks.with(Vec::len)).map(move |i| {
                typeset(text(move || name(i)), text::LABEL)
                    .uppercase()
                    .number_of_lines(1)
                    .h(row_height)
                    .px(space::S2)
                    .py(space::S3)
                    .border_b(stroke::HAIRLINE)
                    .border_color(color::border)
                    .text_color(move || if selected.get() == Some(i) { color::accent() } else { color::foreground() })
            }))
        }));
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .flex_row()
        .rounded(move || if ruled() { radius::NONE } else { radius::MICRO })
        .border(move || if ruled() { space::S0 } else { stroke::BORDER })
        .border_color(color::foreground)
        .bg(color::card)
        .overflow_hidden()
        .child(names)
        .child(scroll().horizontal().flex_1().child(dynamic(move || view().relative().child(scale()).children((0..props.tasks.with(Vec::len)).map(lane)).child(today.clone()))))
}
