//! 0139 SurveyQuestion: one question with lettered answers to pick one or several of, or a five-step scale between two anchors (reference image 2 sequencer keys, image 3 RADIO and CHECKBOX).

use nsh_core::{AccessibilityState, Checked, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        text::typeset,
        text_field::shake,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The kind of a [`SurveyQuestion`]; `single` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SurveyQuestionVariant {
    /// One answer, as radio rows.
    #[default]
    Single,
    /// Any answers, as check rows.
    Multi,
    /// One of five steps; `options` are the low and high anchors.
    Scale,
}

/// The props of [`SurveyQuestion`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SurveyQuestionProps {
    /// The question; screen readers name the answers by it.
    pub question: Prop<SharedString>,
    /// The answers, or the scale's two anchors.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// The readout over the question (`Question 2 of 5`); empty shows none.
    #[prop(default)]
    pub progress: Prop<SharedString>,
    /// The tag after the progress for a required question; empty shows none.
    #[prop(default)]
    pub required: Prop<SharedString>,
    /// Shown while `invalid`.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// No answer yet where one is required: the error shows and the answers shake.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// The chosen answers' indexes (the step from 0 on a scale); the question keeps what is chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<Vec<u32>>,
    /// The kind.
    #[prop(default)]
    pub variant: Prop<SurveyQuestionVariant>,
}

/// What a [`SurveyQuestion`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SurveyQuestionEvent {
    /// The answer changed: the chosen indexes.
    Change(Vec<u32>),
}

/// Steps of a scale.
const STEPS: u32 = 5;

/// The look of an answer row: framed, filled while chosen.
fn row<E: Styled>(e: E, on: impl Fn() -> bool + Copy + 'static) -> E {
    state_transition(e)
        .relative()
        .flex_row()
        .items_center()
        .gap(space::S3)
        .min_h(touch_height(size::CONTROL))
        .pr(space::S3)
        .rounded(radius::MICRO)
        .border(stroke::HAIRLINE)
        .border_color(move || if on() { color::foreground() } else { color::border() })
        .bg(move || if on() { color::muted() } else { color::card() })
        .overflow_hidden()
}

/// A survey question; a chosen row's rail draws down, the scale's carriage slides to the chosen step, a missing answer shakes.
#[component]
pub fn SurveyQuestion(props: SurveyQuestionProps, cx: Scope<SurveyQuestionEvent>) -> impl IntoElement {
    let variant = props.variant;
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let invalid = props.invalid;
    let offset = animated_value(0.0);
    effect(move || {
        if invalid.get() {
            shake(&offset);
        }
    });
    let pick = move |i: u32| {
        chosen.update(|c| match variant.get_untracked() {
            SurveyQuestionVariant::Multi => {
                if let Some(at) = c.iter().position(|x| *x == i) {
                    c.remove(at);
                } else {
                    c.push(i);
                    c.sort_unstable();
                }
            }
            _ => *c = vec![i],
        });
        cx.emit(SurveyQuestionEvent::Change(chosen.get_untracked()));
    };
    let has = move |i: u32| chosen.with(|c| c.contains(&i));
    let answer = move |name: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let at = move || index.get() as u32;
        let rail = animated_value(if has(at()) { 1.0 } else { 0.0 });
        effect(move || animate(&rail, if has(at()) { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
        let multi = move || variant.get() == SurveyQuestionVariant::Multi;
        let parts = move || {
            [
                (view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(space::S1).bg(color::accent).origin_top().bind_transform(TransformKind::ScaleY, &rail)).into_element(),
                (typeset(text(move || char::from(b'A' + (at() % 26) as u8).to_string()), text::LABEL)
                    .w(space::S7)
                    .h_full()
                    .text_center()
                    .py(space::S2)
                    .border_r(stroke::HAIRLINE)
                    .border_color(color::border)
                    .text_color(move || if has(at()) { color::foreground() } else { color::muted_foreground() })).into_element(),
                (typeset(text(name), text::BODY).flex_grow(1.0).flex_shrink(1.0).py(space::S2)).into_element(),
                (view()
                    .size(space::S4)
                    .items_center()
                    .justify_center()
                    .rounded(move || if multi() { radius::KEY } else { radius::PILL })
                    .border(stroke::BORDER)
                    .border_color(color::foreground)
                    .bg(move || if has(at()) && multi() { color::primary() } else { AdaptiveColor::TRANSPARENT })
                    .text_color(color::primary_foreground)
                    .child(dynamic(move || {
                        has(at()).then(|| if multi() { icon().glyph(IconGlyph::Check).size(Size::Small).into_element() } else { view().size(space::S2).rounded(radius::PILL).bg(color::accent).into_element() })
                    }))).into_element(),
            ]
        };
        if variant.get_untracked() == SurveyQuestionVariant::Multi {
            row(
                view()
                    .accessible(true)
                    .role(AccessibilityRole::Checkbox)
                    .label(name)
                    .accessibility_state(move || AccessibilityState { checked: Some(if has(at()) { Checked::True } else { Checked::False }), ..AccessibilityState::default() })
                    .on_press(move || pick(at())),
                move || has(at()),
            )
            .hover(|s| s.border_color(color::foreground))
            .focus_visible(|s| s.border_color(color::ring))
            .children(parts())
            .into_element()
        } else {
            row(nsh_base::radio().checked(move || has(at())).accessibility_label(move || Some(name.get())).on_change(move |_: &bool| pick(at())), move || has(at()))
                .hover(|s| s.border_color(color::foreground))
                .focus_visible(|s| s.border_color(color::ring))
                .children(parts())
                .into_element()
        }
    };
    let wide = signal(0.0_f32);
    let step = animated_value(chosen.with_untracked(|c| c.first().copied().unwrap_or(0)) as f32);
    effect(move || animate(&step, chosen.with(|c| c.first().copied().unwrap_or(0)) as f32, motion::BASE, motion::OUT));
    let end_label = move |i: usize| props.options.with(|o| o.get(i).cloned().unwrap_or_default());
    let scale = move || {
        view()
            .gap(space::S2)
            .child(
                nsh_base::radio_group()
                    .accessibility_label(move || Some(props.question.get()))
                    .relative()
                    .flex_row()
                    .border(stroke::BORDER)
                    .border_color(color::foreground)
                    .rounded(radius::MICRO)
                    .overflow_hidden()
                    .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
                    .child(dynamic(move || {
                        let pitch = (wide.get() - 2.0 * stroke::BORDER.0) / STEPS as f32;
                        chosen.with(|c| !c.is_empty()).then(|| {
                            view()
                                .absolute()
                                .top(space::S0)
                                .bottom(space::S0)
                                .left(space::S0)
                                .w(px(pitch))
                                .bg(color::accent)
                                .bind_transform(TransformKind::TranslateX, &step.interpolate(&[0.0, 1.0], &[0.0, pitch]))
                        })
                    }))
                    .children((0..STEPS).map(move |i| {
                        state_transition(nsh_base::radio())
                            .checked(move || has(i))
                            .on_change(move |_: &bool| pick(i))
                            .accessibility_label(move || Some(format!("{} {}", i + 1, if i == 0 { end_label(0) } else if i + 1 == STEPS { end_label(1) } else { SharedString::default() }).trim_end().to_string().into()))
                            .flex_grow(1.0)
                            .basis(space::S0)
                            .h(touch_height(size::CONTROL_LARGE))
                            .items_center()
                            .justify_center()
                            .border_l(if i == 0 { space::S0 } else { stroke::HAIRLINE })
                            .border_color(color::foreground)
                            .text_color(move || if has(i) { color::accent_foreground() } else { color::foreground() })
                            .hover(move |s| s.bg(move || if has(i) { AdaptiveColor::TRANSPARENT } else { color::muted() }))
                            .focus_visible(move |s| s.bg(move || if has(i) { AdaptiveColor::TRANSPARENT } else { color::muted() }))
                            .child(typeset(text(format!("{}", i + 1)), text::TITLE))
                    })),
            )
            .child(
                view()
                    .flex_row()
                    .justify_between()
                    .child(typeset(text(move || end_label(0)), text::MICRO).uppercase().text_color(color::muted_foreground))
                    .child(typeset(text(move || end_label(1)), text::MICRO).uppercase().text_color(color::muted_foreground)),
            )
    };
    view()
        .w_full()
        .gap(space::S3)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(dynamic(move || (!props.progress.with(|p| p.is_empty())).then(|| typeset(text(props.progress), text::MICRO).uppercase().text_color(color::muted_foreground))))
                .child(dynamic(move || (!props.required.with(|r| r.is_empty())).then(|| typeset(text(props.required), text::MICRO).uppercase().px(space::S1).bg(color::accent).text_color(color::accent_foreground)))),
        )
        .child(typeset(text(props.question), text::TITLE).text_color(color::foreground))
        .child(
            view()
                .bind_transform(TransformKind::TranslateX, &offset)
                .child(dynamic(move || match variant.get() {
                    SurveyQuestionVariant::Scale => scale().into_element(),
                    SurveyQuestionVariant::Single => nsh_base::radio_group()
                        .accessibility_label(move || Some(props.question.get()))
                        .gap(space::S2)
                        .child(each(props.options, SharedString::clone, answer))
                        .into_element(),
                    SurveyQuestionVariant::Multi => view()
                        .accessible(true)
                        .role(AccessibilityRole::Group)
                        .label(props.question)
                        .gap(space::S2)
                        .child(each(props.options, SharedString::clone, answer))
                        .into_element(),
                })),
        )
        .child(dynamic(move || invalid.get().then(|| typeset(text(props.error), text::BODY).text_color(color::destructive))))
}
