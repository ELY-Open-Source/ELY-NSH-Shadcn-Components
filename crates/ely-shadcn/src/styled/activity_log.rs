//! 0279 ActivityLog: who did what and when, newest first, filtered by kind, with older entries loaded on request (reference image 9 console ledger, image 4 channel codes).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    BadgeVariant, ButtonVariant, SegmentedControlVariant, Size, badge, button, segmented_control,
    styled::text::typeset,
    tokens::{color, motion, space, stroke, text},
};

/// The look of an [`ActivityLog`]; `ledger` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ActivityLogVariant {
    /// Ruled rows: time, a kind code, the actor and the action.
    #[default]
    Ledger,
    /// Run-on lines: the time, the actor and action in one sentence, the kind badge.
    Lines,
}

/// The props of [`ActivityLog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ActivityLogProps {
    /// What screen readers call the log; shown upper case over the filter.
    pub label: Prop<SharedString>,
    /// Who did each thing.
    #[prop(default)]
    pub actors: Prop<Vec<SharedString>>,
    /// What each did.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// Each entry's kind, one of the filter words after the first.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Each entry's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The words: four filters (all first), load earlier, nothing matches.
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
    /// The load earlier key was pressed.
    Earlier,
}

/// Filter words before the load key.
const FILTERS: usize = 4;

/// An activity log: entries slide in from the time column one after another whenever the filter changes, and new ones at the top flash their kind code vermilion.
#[component]
pub fn ActivityLog(props: ActivityLogProps, cx: Scope<ActivityLogEvent>) -> impl IntoElement {
    let lines = move || props.variant.get() == ActivityLogVariant::Lines;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let filter = signal(0u32);
    let at = move |list: Prop<Vec<SharedString>>, i: usize| list.with(|l| l.get(i).cloned().unwrap_or_default());
    let matching = move || {
        let f = filter.get() as usize;
        (0..props.actions.with(Vec::len)).filter(|&i| f == 0 || at(props.kinds, i) == word(f)).collect::<Vec<_>>()
    };
    let code = move |i: usize| at(props.kinds, i).chars().next().map(String::from).unwrap_or_default();
    let entry = move |i: usize, order: usize| {
        let (slide, flash) = (animated_value(if reduce_motion() { 1.0 } else { 0.0 }), animated_value(0.0));
        if !reduce_motion() {
            slide.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).delay(motion::FAST / 2.0 * order as f32).easing(motion::OUT));
            if order == 0 {
                flash.keyframes([Keyframe::new(1.0), Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::HOLD).easing(motion::OUT));
            }
        }
        let said = move || format!("{} {} {}, {}", at(props.times, i), at(props.actors, i), at(props.actions, i), at(props.kinds, i));
        view()
            .accessible(true)
            .label(said)
            .flex_row()
            .items_start()
            .gap(space::S3)
            .py(space::S2)
            .border_b(stroke::HAIRLINE)
            .border_color(color::border)
            .bind_opacity(&slide)
            .bind_transform(TransformKind::TranslateX, &slide.interpolate(&[0.0, 1.0], &[-space::S4.0, 0.0]))
            .child(typeset(text(move || at(props.times, i)), text::BODY).number_of_lines(1).w(space::S9 + space::S2).flex_shrink_0().text_color(color::muted_foreground))
            .child(dynamic(move || {
                if lines() {
                    view()
                        .flex_row()
                        .flex_1()
                        .items_start()
                        .gap(space::S2)
                        .child(typeset(text(move || SharedString::from(format!("{} {}", at(props.actors, i), at(props.actions, i)))), text::BODY).flex_1().text_color(color::card_foreground))
                        .child(badge().label(move || at(props.kinds, i)).variant(BadgeVariant::Outline).size(Size::Small))
                        .into_element()
                } else {
                    view()
                        .flex_row()
                        .flex_1()
                        .gap(space::S3)
                        .child(
                            view()
                                .relative()
                                .size(space::S5)
                                .items_center()
                                .justify_center()
                                .border(stroke::BORDER)
                                .border_color(color::foreground)
                                .child(view().absolute().inset(space::S0).bg(color::accent).bind_opacity(&flash))
                                .child(typeset(text(move || SharedString::from(code(i))), text::MICRO).text_color(color::foreground)),
                        )
                        .child(
                            view()
                                .flex_1()
                                .min_w(space::S0)
                                .child(typeset(text(move || at(props.actors, i)), text::LABEL).uppercase().number_of_lines(1).text_color(color::foreground))
                                .child(typeset(text(move || at(props.actions, i)), text::BODY).text_color(color::card_foreground)),
                        )
                        .into_element()
                }
            }))
    };
    view()
        .w_full()
        .gap(space::S3)
        .child(
            segmented_control()
                .label(props.label)
                .items(Prop::bind(move || (0..FILTERS).map(word).collect::<Vec<_>>()))
                .value(Prop::bind(move || filter.get()))
                .variant(SegmentedControlVariant::Solid)
                .size(Size::Small)
                .on_change(move |f: &u32| {
                    filter.set(*f);
                    cx.emit(ActivityLogEvent::Filter(*f));
                }),
        )
        .child(
            view()
                .accessible(true)
                .role(AccessibilityRole::List)
                .label(props.label)
                .border_t(stroke::BORDER)
                .border_color(color::foreground)
                .child(dynamic(move || {
                    let shown = matching();
                    if shown.is_empty() {
                        typeset(text(move || word(FILTERS + 1)), text::BODY).py(space::S4).text_center().text_color(color::muted_foreground).into_element()
                    } else {
                        view().children(shown.into_iter().enumerate().map(|(order, i)| entry(i, order)).collect::<Vec<_>>()).into_element()
                    }
                })),
        )
        .child(view().flex_row().justify_center().child(button().label(Prop::bind(move || word(FILTERS))).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(ActivityLogEvent::Earlier))))
}
