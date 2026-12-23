//! 0279 ActivityLog: who did what and when, newest first, narrowed by kind, with older entries loaded on request.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    BadgeVariant, ButtonVariant, Size, badge, button, segmented_control,
    motion::animate,
    styled::{
        avatar::avatar,
        look::named,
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
    let at = move |list: Prop<Vec<SharedString>>, i: usize| list.with(|l| l.get(i).cloned().unwrap_or_default());
    let kept = move || (0..FILTERS).filter(|f| !word(*f).is_empty()).collect::<Vec<_>>();
    let matching = move || {
        let f = Some(filter.get() as usize).filter(|f| !word(*f).is_empty()).unwrap_or_default();
        (0..props.actions.with(Vec::len)).filter(|&i| f == 0 || at(props.kinds, i) == word(f)).collect::<Vec<_>>()
    };
    let shown = animated_value(1.0);
    let entry = move |i: usize| {
        let kind = move || when(move || !at(props.kinds, i).is_empty(), move || badge().label(move || at(props.kinds, i)).variant(BadgeVariant::Outline));
        let time = move || aside(text(move || at(props.times, i)).number_of_lines(1)).tabular_nums().line_height(text::BODY.line_height).flex_shrink_0();
        let actor = move || typeset(text(move || at(props.actors, i)).number_of_lines(1), text::LABEL).flex_shrink(1.0).text_color(color::foreground);
        let action = move || typeset(text(move || at(props.actions, i)), text::BODY).flex_shrink(1.0).text_color(color::muted_foreground);
        let body = move || {
            if compact() {
                view()
                    .flex_row()
                    .flex_1()
                    .items_start()
                    .gap(space::S3)
                    .child(time().min_w(space::S10))
                    .child(view().flex_1().min_w(space::S0).flex_row().flex_wrap().gap_x(space::S1_5).child(actor()).child(action()))
                    .child(kind())
                    .into_element()
            } else {
                view()
                    .flex_row()
                    .flex_1()
                    .gap(space::S3)
                    .child(avatar().name(move || at(props.actors, i)))
                    .child(view().flex_1().min_w(space::S0).child(view().flex_row().items_center().gap(space::S2).child(actor()).child(kind())).child(action()))
                    .child(time())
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
            typeset(text(move || word(FILTERS + 1)), text::BODY).py(space::S8).text_center().text_color(color::muted_foreground).into_element()
        } else {
            let last = found.len() - 1;
            view().children(found.into_iter().enumerate().map(|(order, i)| entry(i).border_b(if order == last { space::S0 } else { stroke::BORDER }).border_color(color::border)).collect::<Vec<_>>()).into_element()
        }
    });
    view()
        .w_full()
        .gap(space::S2)
        .child(
            segmented_control()
                .label(props.label)
                .items(Prop::bind(move || kept().into_iter().map(word).collect::<Vec<_>>()))
                .value(Prop::bind(move || kept().iter().position(|f| *f == filter.get() as usize).unwrap_or_default() as u32))
                .size(Size::Small)
                .on_change(move |place: &u32| {
                    let f = untracked(kept)[*place as usize] as u32;
                    filter.set(f);
                    shown.set(0.0);
                    animate(&shown, 1.0, motion::BASE, motion::OUT);
                    cx.emit(ActivityLogEvent::Filter(f));
                }),
        )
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