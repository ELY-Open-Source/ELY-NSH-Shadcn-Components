//! 0279 ActivityLog: who did what and when, newest first, narrowed by kind, with older entries loaded on request.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    BadgeVariant, ButtonVariant, Size, badge, button, segmented_control,
    motion::animate,
    styled::{
        avatar::avatar,
        look::{named, says},
        message_bubble::{aside, joined},
        text::typeset,
    },
    tokens::{color, motion, space, stroke, text},
};

/// The look of an [`ActivityLog`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ActivityLogVariant {
    /// Each entry with its actor's avatar, the action under the name.
    #[default]
    Default,
    /// One line for each: the time, who did what, and the kind.
    Compact,
}

/// The props of [`ActivityLog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ActivityLogProps {
    /// The heading over the filter; screen readers name the log by it.
    pub label: Prop<SharedString>,
    /// Who did each thing.
    #[prop(default)]
    pub actors: Prop<Vec<SharedString>>,
    /// What each did.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// Each entry's kind: one of the filter words after the first.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Each entry's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The words: four filters with all entries first, of which one without its word is left out, the button for older entries, which is left out without it, and what shows when nothing matches.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ActivityLogVariant>,
}

/// What an [`ActivityLog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ActivityLogEvent {
    /// The filter changed: its index, 0 for all.
    #[args(index)]
    Filter(u32),
    /// The button for older entries was pressed.
    Earlier,
}

/// The filter words.
const FILTERS: usize = 4;

/// The entries of the chosen kind; they fade in together when it changes.
#[component]
pub fn ActivityLog(props: ActivityLogProps, cx: Scope<ActivityLogEvent>) -> impl IntoElement {
    let compact = move || props.variant.get() == ActivityLogVariant::Compact;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let filter = signal(0u32);
    // A filter that lost its word is over; it does not come back with the word.
    effect(move || {
        if !says(&word(filter.get() as usize)) {
            filter.set(0);
        }
    });
    let at = move |list: Prop<Vec<SharedString>>, i: usize| list.with(|l| l.get(i).cloned().unwrap_or_default());
    // The filter in effect: one that lost its word gives way to the first with one, as the control shows.
    let active = move || Some(filter.get() as usize).into_iter().chain(0..FILTERS).find(|f| says(&word(*f)));
    let matching = move || {
        let kind = active().filter(|f| *f > 0).map(word);
        let entries = props.actors.with(Vec::len).max(props.actions.with(Vec::len));
        (0..entries).filter(|&i| (says(&at(props.actors, i)) || says(&at(props.actions, i))) && kind.as_ref().is_none_or(|k| at(props.kinds, i) == *k)).collect::<Vec<_>>()
    };
    let timed = move || props.times.with(|t| t.iter().any(|t| says(t)));
    let shown = animated_value(1.0);
    let entry = move |i: usize| {
        let kind = move || when(move || says(&at(props.kinds, i)), move || badge().label(move || at(props.kinds, i)).variant(BadgeVariant::Outline));
        let time = move || when(move || says(&at(props.times, i)), move || aside(text(move || at(props.times, i)).number_of_lines(1)).tabular_nums().line_height(text::BODY.line_height));
        let actor = move || when(move || says(&at(props.actors, i)), move || typeset(text(move || at(props.actors, i)).number_of_lines(1), text::LABEL).flex_shrink(1.0).text_color(color::foreground));
        let action = move || when(move || says(&at(props.actions, i)), move || typeset(text(move || at(props.actions, i)), text::BODY).flex_shrink(1.0).text_color(color::muted_foreground));
        let body = move || {
            if compact() {
                view()
                    .flex_row()
                    .flex_1()
                    .items_start()
                    .gap(space::S3)
                    .child(when(timed, move || view().min_w(space::S10).max_w(relative(0.3)).flex_shrink_0().child(time())))
                    .child(view().flex_1().min_w(space::S0).flex_row().flex_wrap().gap_x(space::S1_5).child(actor()).child(action()))
                    .child(view().max_w(relative(0.3)).child(kind()))
                    .into_element()
            } else {
                view()
                    .flex_row()
                    .flex_1()
                    .gap(space::S3)
                    .child(avatar().name(move || at(props.actors, i)))
                    .child(view().flex_1().min_w(space::S0).child(view().flex_row().items_center().gap(space::S2).child(actor()).child(view().max_w(relative(0.5)).child(kind()))).child(action()))
                    .child(view().max_w(relative(0.3)).flex_shrink_0().child(time()))
                    .into_element()
            }
        };
        view()
            .accessible(true)
            .label(move || joined(&[joined(&[at(props.times, i), at(props.actors, i), at(props.actions, i)], " "), at(props.kinds, i)], ", "))
            .flex_row()
            .py(move || if compact() { space::S2 } else { space::S3 })
            .child(dynamic(body))
    };
    let entries = dynamic(move || {
        let found = matching();
        if found.is_empty() {
            named(move || word(FILTERS + 1), move || typeset(text(move || word(FILTERS + 1)), text::BODY).py(space::S8).text_center().text_color(color::muted_foreground))
        } else {
            let last = found.len() - 1;
            view().children(found.into_iter().enumerate().map(|(order, i)| entry(i).border_b(if order == last { space::S0 } else { stroke::BORDER }).border_color(color::border)).collect::<Vec<_>>()).into_element()
        }
    });
    view()
        .w_full()
        .gap(space::S2)
        .child(when(
            move || active().is_some(),
            move || {
                segmented_control()
                    .label(props.label)
                    .items(Prop::bind(move || (0..FILTERS).map(word).collect::<Vec<_>>()))
                    .value(Prop::bind(move || active().unwrap_or_default() as u32))
                    .size(Size::Small)
                    .on_change(move |f: &u32| {
                        filter.set(*f);
                        shown.set(0.0);
                        animate(&shown, 1.0, motion::BASE, motion::OUT);
                        cx.emit(ActivityLogEvent::Filter(*f));
                    })
            },
        ))
        .child(
            view()
                .accessible(true)
                .role(AccessibilityRole::List)
                .label(props.label)
                .bind_opacity(&shown)
                .bind_transform(TransformKind::TranslateY, &shown.interpolate(&[0.0, 1.0], &[space::S1.0, 0.0]))
                .child(entries),
        )
        .child(view().flex_row().justify_center().child(named(move || word(FILTERS), move || button().label(move || word(FILTERS)).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(ActivityLogEvent::Earlier)))))
}