//! 0151 Timeline: events on a thin rail, checked when done, pulsing while current, each opening to its detail.

use nsh_core::{KeyEvent, prelude::*};

use crate::{
    BadgeVariant, Size,
    adaptive::touch_height,
    badge,
    motion::state_transition,
    styled::{
        icon::{IconGlyph, IconVariant, icon, side},
        look::{appear, choices, named, ringed, says, turn},
        stat_card::spoken,
        text::{measure, typeset},
    },
    tokens::{color, motion, opacity, radius, size, space, stroke, text},
};

/// The look of a [`Timeline`]; `rail` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TimelineVariant {
    /// The times in a column before the rail.
    #[default]
    Rail,
    /// Each time over its event, for narrow places.
    Stacked,
}

/// The props of [`Timeline`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimelineProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The event titles, oldest first.
    #[prop(default)]
    pub events: Prop<Vec<SharedString>>,
    /// Each event's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each event's detail, shown while it is open.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The badge on the current event; empty shows none.
    #[prop(default)]
    pub now: Prop<SharedString>,
    /// The current event's index: those before it are done, those after it to come. The number of events when all are done.
    #[prop(default)]
    pub current: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TimelineVariant>,
}

/// What a [`Timeline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimelineEvent {
    /// An event was opened or closed: its index.
    Select(u32),
}

/// The side of the marks drawn beside the check, as wide as its ring.
const MARK: Points = px(space::S3.0 + space::S0_5.0);

/// The most of the width the times take.
const TIMES: f32 = 0.5;

/// Events the Up and Down keys open one after another; one at a time is open.
#[component]
pub fn Timeline(props: TimelineProps, cx: Scope<TimelineEvent>) -> impl IntoElement {
    let open = signal(None::<usize>);
    let stacked = move || props.variant.get() == TimelineVariant::Stacked;
    let pulse = animated_value(1.0);
    let live = computed(move || (props.current.get() as usize) < props.events.with(Vec::len));
    effect(move || {
        if reduce_motion() || !live.get() {
            pulse.set(1.0);
        } else {
            pulse.keyframes([Keyframe::new(1.0), Keyframe::new(opacity::LOW), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).infinite());
        }
    });
    let shown = choices(props.events);
    let gutter = computed(move || shown.with(|s| props.times.with(|t| s.iter().filter_map(|(i, _)| t.get(*i)).map(|s| measure(s, text::BODY)).fold(0.0, f32::max))).ceil() + stroke::BORDER.0);
    // The height of an event that is not open, and the room above and below its title.
    let line = touch_height(size::CONTROL_LARGE);
    let rim = (line - text::LABEL.line_height) / 2.0;
    let event = move |entry: ReadSignal<(usize, SharedString)>, place: ReadSignal<usize>| {
        let (at, title) = (move || entry.get().0, move || entry.get().1);
        let of = move |list: Prop<Vec<SharedString>>| list.with(|l| l.get(at()).cloned().unwrap_or_default());
        let (time, detail) = (move || of(props.times), move || of(props.details));
        let state = move || (at() as u32).cmp(&props.current.get());
        let now = move || if state().is_eq() { props.now.get() } else { SharedString::default() };
        let is_open = signal(false);
        effect(move || is_open.set(open.get() == Some(at())));
        let mark = dynamic(move || {
            let ring = |width: Points| view().size(MARK).items_center().justify_center().rounded(radius::FULL).border(width);
            if state().is_lt() {
                icon().glyph(IconGlyph::Success).size(Size::Small).into_element()
            } else if state().is_eq() {
                ring(stroke::LINE).border_color(color::primary).child(view().size(space::S1_5).rounded(radius::FULL).bg(color::primary).bind_opacity(&pulse)).into_element()
            } else {
                ring(stroke::BORDER).border_color(color::muted_foreground).into_element()
            }
        });
        let last = move || place.get() + 1 == shown.with(Vec::len);
        let rail = view()
            .w(side(Size::Small))
            .items_center()
            .text_color(color::foreground)
            .child(view().h(line).justify_center().child(mark))
            .child(view().flex_1().w(stroke::BORDER).mt(space::S1 - (line - side(Size::Small)) / 2.0).mb(space::S1 - (line - side(Size::Small)) / 2.0).bg(color::border).style_when(last, |s| s.invisible()));
        // The badge goes under a title that leaves it no room.
        let titled = view()
            .flex_1()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap_x(space::S2)
            .child(typeset(text(title), text::LABEL).flex_shrink(1.0).text_color(move || if state().is_gt() { color::muted_foreground() } else { color::foreground() }))
            .child(dynamic(move || says(&now()).then(|| badge().label(props.now).variant(BadgeVariant::Secondary).size(Size::Small))));
        let heading = view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .child(titled)
            .child(dynamic(move || says(&detail()).then(|| turn(view(), is_open).child(icon().glyph(IconGlyph::ChevronDown).variant(IconVariant::Muted).size(Size::Small)))));
        let body = dynamic(move || (is_open.get() && says(&detail())).then(|| appear(view()).origin_top_left().pt(space::S1).child(typeset(text(detail), text::BODY).text_color(color::muted_foreground))));
        let content = state_transition(view())
            .flex_1()
            .px(space::S2)
            .py(rim)
            .rounded(radius::MD)
            .group_hover(|s| s.bg(color::accent))
            .group_focus_visible(ringed)
            .child(dynamic(move || (stacked() && says(&time())).then(|| typeset(text(time), text::CAPTION).tabular_nums().text_color(color::muted_foreground))))
            .child(heading)
            .child(body);
        nsh_base::button()
            .accessibility_label(move || Some(spoken([time(), title(), now()]).into()))
            .accessibility_description(move || if is_open.get() { detail() } else { SharedString::default() })
            .expanded(move || says(&detail()).then(|| is_open.get()))
            .on_press(move || {
                open.set(if is_open.get_untracked() { None } else { Some(untracked(at)) });
                cx.emit(TimelineEvent::Select(untracked(at) as u32));
            })
            .group()
            .flex_row()
            .gap(space::S1)
            .child(view().w(move || px(gutter.get())).max_w(relative(TIMES)).mr(space::S3).py(rim).style_when(stacked, |s| s.hidden()).child(named(time, move || typeset(text(time), text::BODY).text_right().tabular_nums().text_color(color::muted_foreground))))
            .child(rail)
            .child(content)
    };
    let step = move |e: &KeyEvent| {
        let events = shown.get_untracked();
        let count = events.len();
        let place = |at: usize| events.partition_point(|(i, _)| *i < at);
        // From an open event that has gone, down goes to the one now in its place.
        let below = |at: usize| events.partition_point(|(i, _)| *i <= at);
        let next = match (e.key.as_ref(), open.get_untracked()) {
            ("ArrowDown", Some(at)) if below(at) < count => below(at),
            ("ArrowUp", Some(at)) if place(at) > 0 => place(at) - 1,
            ("ArrowDown" | "ArrowUp", None) if count > 0 => place(props.current.get_untracked() as usize).min(count - 1),
            _ => return,
        };
        let next = events[next].0;
        open.set(Some(next));
        cx.emit(TimelineEvent::Select(next as u32));
    };
    view().role(AccessibilityRole::List).label(props.label).on_key_down(step).w_full().child(each(shown, |e: &(usize, SharedString)| e.1.clone(), event))
}
