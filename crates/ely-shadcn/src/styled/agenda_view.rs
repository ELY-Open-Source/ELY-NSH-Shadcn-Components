//! 0208 AgendaView: the bookings day by day, a date plate heading each day (reference image 9 db rows, image 2 status lamps).

use chrono::{Datelike, NaiveDate, NaiveTime};
use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        calendar::{day, local_now},
        text::typeset,
        time_picker::time,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of an [`AgendaView`]; `ruled` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AgendaViewVariant {
    /// A large date plate beside each day's rows.
    #[default]
    Ruled,
    /// One line heading each day.
    Compact,
}

/// The props of [`AgendaView`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AgendaViewProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// Each booking: its date (`2026-12-09`), from and to (`09:00`), title and detail.
    #[prop(default)]
    pub events: Prop<Vec<Vec<SharedString>>>,
    /// The seven weekday names, Sunday first.
    #[prop(default)]
    pub weekdays: Prop<Vec<SharedString>>,
    /// The twelve month names, January first.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// The tag on today's day.
    #[prop(default)]
    pub today: Prop<SharedString>,
    /// Shown without bookings.
    #[prop(default)]
    pub empty: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AgendaViewVariant>,
}

/// What an [`AgendaView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AgendaViewEvent {
    /// A booking was pressed: its index in `events`.
    #[args(index)]
    Select(u32),
}

/// A booking read from its fields.
#[derive(Clone, PartialEq)]
struct Entry {
    at: usize,
    date: NaiveDate,
    from: NaiveTime,
    to: NaiveTime,
    title: SharedString,
    detail: SharedString,
}

/// The bookings by date then time; a malformed one is logged and left out.
fn entries(events: &[Vec<SharedString>]) -> Vec<Entry> {
    let mut all: Vec<Entry> = events
        .iter()
        .enumerate()
        .filter_map(|(at, e)| {
            let field = |i: usize| e.get(i).cloned().unwrap_or_default();
            let entry = (|| Some(Entry { at, date: day(&field(0))?, from: time(&field(1))?, to: time(&field(2))?, title: field(3), detail: field(4) }))();
            if entry.is_none() {
                log::error!("agenda view: booking {at} needs a date, HH:MM from and to: {e:?}");
            }
            entry
        })
        .collect();
    all.sort_by_key(|e| (e.date, e.from));
    all
}

/// An agenda: rows slide in one after another; today's lamp breathes beside its tag; a pressed row fills in ink.
#[component]
pub fn AgendaView(props: AgendaViewProps, cx: Scope<AgendaViewEvent>) -> impl IntoElement {
    let ruled = move || props.variant.get() == AgendaViewVariant::Ruled;
    let all = computed(move || props.events.with(|e| entries(e)));
    let chosen = signal(None::<usize>);
    let today = local_now().date();
    let name = move |names: Prop<Vec<SharedString>>, at: usize| names.with(|n| n.get(at).cloned().unwrap_or_default());
    let lamp = animated_value(1.0);
    if !reduce_motion() {
        lamp.keyframes([Keyframe::new(1.0), Keyframe::new(0.3), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).infinite());
    }
    let row = move |e: Entry, order: usize| {
        let at = e.at;
        let on = move || chosen.get() == Some(at);
        let shown = animated_value(1.0);
        if !reduce_motion() {
            shown.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).delay(motion::FAST * order as f32).easing(motion::OUT));
        }
        let span = format!("{}–{}", e.from.format("%H:%M"), e.to.format("%H:%M"));
        let ink = move |off: fn() -> AdaptiveColor| move || if on() { color::primary_foreground() } else { off() };
        state_transition(nsh_base::button())
            .accessibility_label(Some(SharedString::from(format!("{} {}", e.title, span))))
            .on_press(move || {
                chosen.set(Some(at));
                cx.emit(AgendaViewEvent::Select(at as u32));
            })
            .flex_row()
            .items_center()
            .gap(space::S3)
            .min_h(touch_height(size::CONTROL_LARGE))
            .px(space::S3)
            .py(space::S1)
            .border_b(stroke::HAIRLINE)
            .border_color(color::border)
            .bg(move || if on() { color::primary() } else { color::card() })
            .hover(|s| s.border_color(color::foreground))
            .focus_visible(|s| s.border_color(color::ring))
            .bind_opacity(&shown)
            .bind_transform(TransformKind::TranslateX, &shown.interpolate(&[0.0, 1.0], &[space::S4.0, 0.0]))
            .child(typeset(text(span), text::MICRO).w(space::S9).text_color(ink(color::muted_foreground)))
            .child(view().w(stroke::BORDER).self_stretch().bg(color::accent))
            .child(
                view()
                    .flex_1()
                    .child(typeset(text(e.title), text::LABEL).uppercase().number_of_lines(1).text_color(ink(color::foreground)))
                    .child(typeset(text(e.detail), text::BODY).number_of_lines(1).text_color(ink(color::muted_foreground))),
            )
    };
    let heading = move |date: NaiveDate| {
        let weekday = name(props.weekdays, date.weekday().num_days_from_sunday() as usize);
        let month = name(props.months, date.month0() as usize);
        let tag = (date == today).then(|| {
            view()
                .flex_row()
                .items_center()
                .gap(space::S1)
                .child(view().size(space::S2).rounded(radius::PILL).bg(color::accent).bind_opacity(&lamp))
                .child(typeset(text(props.today), text::MICRO).uppercase().text_color(color::accent))
        });
        if ruled() {
            view()
                .w(space::S9)
                .p(space::S2)
                .gap(space::S1)
                .border_r(stroke::HAIRLINE)
                .border_color(color::border)
                .child(typeset(text(format!("{:02}", date.day())), text::READOUT).text_color(color::foreground))
                .child(typeset(text(format!("{weekday} {month}")), text::MICRO).uppercase().text_color(color::muted_foreground))
                .children(tag)
        } else {
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .px(space::S3)
                .py(space::S1)
                .bg(color::muted)
                .child(typeset(text(format!("{weekday} {:02} {month}", date.day())), text::LABEL).uppercase().text_color(color::foreground))
                .children(tag)
        }
    };
    let days = move || {
        let all = all.get();
        if all.is_empty() {
            return view().p(space::S5).items_center().child(typeset(text(props.empty), text::BODY).text_color(color::muted_foreground)).into_element();
        }
        let mut order = 0;
        let mut groups: Vec<(NaiveDate, Vec<Entry>)> = Vec::new();
        for e in all {
            match groups.last_mut() {
                Some((d, list)) if *d == e.date => list.push(e),
                _ => groups.push((e.date, vec![e])),
            }
        }
        view()
            .children(groups.into_iter().map(|(date, list)| {
                let rows = list.into_iter().map(|e| {
                    order += 1;
                    row(e, order - 1)
                }).collect::<Vec<_>>();
                let body = view().flex_1().children(rows);
                let group = if ruled() { view().flex_row().child(heading(date)).child(body) } else { view().child(heading(date)).child(body) };
                group.border_b(stroke::BORDER).border_color(color::foreground)
            }))
            .into_element()
    };
    view()
        .role(AccessibilityRole::List)
        .label(props.label)
        .w_full()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .overflow_hidden()
        .child(dynamic(days))
}
