//! 0162 GanttChart: tasks as rounded bars on a grid of days, a line at today.

use nsh_core::prelude::*;

use crate::{
    adaptive::{touch_height, touch_min},
    motion::state_transition,
    styled::{
        data_table::{PAD, TITLE, frame, rail},
        look::{named, ringed, says, told},
        text::{fill, measure, typeset},
    },
    tokens::{color, opacity, radius, shadow, size, space, stroke, text},
};

/// The look of a [`GanttChart`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum GanttChartVariant {
    /// Bars filled in the primary color.
    #[default]
    Default,
    /// Quiet bars in a border.
    Outline,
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
    /// Each task's length in days, 1 at least.
    #[prop(default)]
    pub durations: Prop<Vec<u32>>,
    /// The day the line stands on, in view at first; 0 draws none.
    #[prop(default)]
    pub today: Prop<u32>,
    /// The word on the line, and a day of the scale, `{n}` its number.
    #[prop(default)]
    pub marks: Prop<Vec<SharedString>>,
    /// What screen readers hear on a bar: `{task}`, and its first and last day as `{start}` and `{end}`; the task's name without it.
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
const DAY: Points = space::S8;

/// Days between the numbers of the scale.
const EVERY: u32 = 5;

/// The scale is drawn this many days at a time: those in view and as many on either side.
const PART: u32 = 64;

/// The most of the width the names take.
const NAMES: f32 = 0.5;

/// The strength of the lines between the days that have no number.
const FAINT: f32 = opacity::DISABLED;

/// Rows of names beside a schedule that scrolls sideways; the pressed bar is ringed and its row shaded.
#[component]
pub fn GanttChart(props: GanttChartProps, cx: Scope<GanttChartEvent>) -> impl IntoElement {
    let selected = signal(None::<usize>);
    let shown = told(props.tasks);
    let name = move |i: usize| props.tasks.with(|t| t.get(i).cloned().unwrap_or_default());
    let start = move |i: usize| props.starts.with(|s| s.get(i).copied().unwrap_or(1)).max(1);
    let end = move |i: usize| start(i).saturating_add(props.durations.with(|d| d.get(i).copied().unwrap_or(1)).max(1) - 1);
    let days = computed(move || shown.get().into_iter().map(end).max().unwrap_or(1).max(props.today.get()));
    let mark = move |at: usize| props.marks.with(|m| m.get(at).cloned().unwrap_or_default());
    let row = touch_height(size::CONTROL_LARGE) + stroke::BORDER;
    let shade = move |i: usize| if selected.get() == Some(i) { color::muted() } else { AdaptiveColor::TRANSPARENT };
    let line = move |i: usize| state_transition(view()).relative().h(row).border_t(stroke::BORDER).border_color(color::border).bg(move || shade(i));
    let names = view()
        .max_w(relative(NAMES))
        .flex_shrink(0.0)
        .border_r(stroke::BORDER)
        .border_color(color::border)
        .child(view().h(size::HEADER))
        .child(dynamic(move || {
            let rows = shown.get().into_iter().map(|i| {
                let words = typeset(text(move || name(i)).number_of_lines(1), text::BODY).text_color(color::foreground).style_when(move || selected.get() == Some(i), |s| s.font_weight(FontWeight(text::LABEL.weight)));
                line(i).justify_center().pl(PAD + space::S1).pr(space::S2).child(rail(move || selected.get() == Some(i))).child(words.min_w(move || px(measure(&name(i), text::LABEL)).min(size::TOUCH_MIN)))
            });
            rows.collect::<Vec<_>>()
        }));
    let bar = move |i: usize| {
        let filled = move || props.variant.get() == GanttChartVariant::Default;
        let look = state_transition(view())
            .h(space::S6)
            .w(move || DAY * (end(i) - start(i) + 1) as f32)
            .rounded(radius::MD)
            .border(stroke::BORDER)
            .border_color(move || if filled() { AdaptiveColor::TRANSPARENT } else { color::input() })
            .bg(move || if filled() { color::primary() } else { color::secondary() })
            .shadow(shadow::XS)
            .group_hover(move |s| s.bg(move || if filled() { color::primary().opacity(opacity::HOVER) } else { color::accent() }))
            .style_when(move || selected.get() == Some(i), ringed)
            .group_focus_visible(ringed);
        nsh_base::button()
            .accessibility_label(move || {
                let words = props.bar.with(|b| fill(b, &[("task", &name(i)), ("start", &start(i).to_string()), ("end", &end(i).to_string())]));
                Some(if !says(&words) { name(i) } else { words })
            })
            .selected(move || selected.get() == Some(i))
            .on_press(move || {
                selected.set(Some(i));
                cx.emit(GanttChartEvent::Select(i as u32));
            })
            .group()
            .absolute()
            .top(space::S0)
            .bottom(space::S0)
            .left(move || DAY * (start(i) - 1) as f32)
            .min_w(touch_min())
            .justify_center()
            .child(look)
    };
    // The parts of the scale in view, the first and the last.
    let parts = signal((0_u32, 0_u32));
    let past = stored(space::S0);
    let look = move |width: Points| {
        let from = past.get();
        let part = |at: Points| (at.0.max(0.0) / DAY.0) as u32 / PART;
        let now = (part(from), part(from + width));
        if now != parts.get_untracked() {
            parts.set(now);
        }
    };
    let drawn = computed(move || {
        let (first, last) = parts.get();
        (first.saturating_sub(1) * PART + 1..=(last.saturating_add(2)).saturating_mul(PART).min(days.get())).collect::<Vec<_>>()
    });
    let tick = move |d: ReadSignal<u32>, _: ReadSignal<usize>| {
        let d = d.get_untracked();
        let numbered = d % EVERY == 1;
        // Today's own column has its word in place of a number.
        let words = dynamic(move || {
            (numbered && d != props.today.get() && says(&mark(1))).then(|| typeset(text(move || mark(1).replace("{n}", &d.to_string())), text::CAPTION).absolute().left(space::S1_5).top(size::HEADER - space::S1 - text::CAPTION.line_height).whitespace_nowrap().tabular_nums().text_color(color::muted_foreground))
        });
        view().absolute().top(space::S0).bottom(space::S0).left(DAY * (d - 1) as f32).w(DAY).border_l(if d == 1 { space::S0 } else { stroke::BORDER }).border_color(move || if numbered { color::border() } else { color::border().opacity(FAINT) }).child(words)
    };
    let scale = view().absolute().inset(space::S0).child(each(drawn, |d: &u32| *d, tick));
    let today = dynamic(move || {
        (props.today.get() > 0).then(|| {
            let middle = move || DAY * (props.today.get() as f32 - 0.5);
            let word = move || typeset(text(move || mark(0)), TITLE).px(space::S1_5).py(space::S0_5).rounded(radius::FULL).bg(color::info).text_color(color::background).whitespace_nowrap();
            view()
                .absolute()
                .top(space::S0)
                .bottom(space::S0)
                .left(move || middle() - DAY)
                .w(DAY * 2.0)
                .items_center()
                .pointer_events(nsh_core::PointerEvents::None)
                .pt(space::S1)
                .child(named(move || mark(0), word))
                .child(view().flex_1().w(stroke::LINE).bg(color::info))
        })
    });
    let schedule = view().relative().w(move || DAY * days.get() as f32).min_w(relative(1.0)).child(scale).child(view().h(size::HEADER)).child(dynamic(move || shown.get().into_iter().map(|i| line(i).child(bar(i))).collect::<Vec<_>>())).child(today);
    // A today past the right edge is brought into view once, two days after it too.
    let (me, placed) = (element_ref(), signal(false));
    let place = move |b: &Bounds<Points>| {
        let over = DAY * (props.today.get_untracked().saturating_add(2)) as f32 - b.size.width;
        if !placed.get_untracked() && over.0 > 0.0 {
            let days = (over / DAY).ceil();
            // A number reaches into the next day, so it goes with its own.
            let days = if days as u32 % EVERY == 1 { days + 1.0 } else { days };
            past.replace(DAY * days);
            me.scroll_to(Point::new(DAY * days, space::S0), false);
        }
        placed.set(true);
        look(b.size.width);
    };
    frame(view())
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .flex_row()
        .child(names)
        .child(scroll().horizontal().element_ref(&me).on_layout(place).on_scroll(move |e: &ScrollEvent| {
            past.replace(e.offset.x);
            look(e.size.width);
        }).flex_1().child(schedule))
}
