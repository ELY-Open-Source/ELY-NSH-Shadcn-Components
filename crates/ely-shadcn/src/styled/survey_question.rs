//! 0139 SurveyQuestion: a question with one answer, several answers or a scale of five.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    BadgeVariant, Size, badge,
    adaptive::touch_height,
    motion::{spring, state_transition},
    styled::{
        checkbox::{check_box, option_label},
        checkbox_group::mark,
        icon::IconGlyph,
        look::{named, raised, ringed, says},
        radio_group::ring,
        text::typeset,
        text_field::{hint_line, shake},
    },
    tokens::{color, motion, opacity, radius, shadow, size, space, stroke, text},
};

/// The kind of a [`SurveyQuestion`]; `single` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SurveyQuestionVariant {
    /// One of the answers.
    #[default]
    Single,
    /// Any of the answers.
    Multi,
    /// One of five steps between the two ends in `options`.
    Scale,
}

/// The props of [`SurveyQuestion`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SurveyQuestionProps {
    /// The question; screen readers name the answers by it.
    pub question: Prop<SharedString>,
    /// The answers, one without a text left out, or what the lowest and the highest step of a scale mean.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// The line over the question, such as "Question 2 of 5"; empty shows none.
    #[prop(default)]
    pub progress: Prop<SharedString>,
    /// The badge of a question that must be answered; empty shows none.
    #[prop(default)]
    pub required: Prop<SharedString>,
    /// The line under the answers while `invalid`; empty shows none.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// An answer is missing: `error` shows and the answers shake once.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// The indexes of the chosen answers, or of the chosen step; the question keeps what is chosen until the app sets others.
    #[prop(default)]
    pub value: Prop<Vec<u32>>,
    /// The kind.
    #[prop(default)]
    pub variant: Prop<SurveyQuestionVariant>,
}

/// What a [`SurveyQuestion`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SurveyQuestionEvent {
    /// The answer changed: the chosen indexes, in order.
    Change(Vec<u32>),
}

/// Steps of a scale.
const STEPS: u32 = 5;

/// The look of an answer: a bordered row, its border and fill in the primary color while chosen.
fn answer_row<E: ComponentBuilder + Styled>(row: E, on: impl Fn() -> bool + Copy + 'static) -> E {
    let chosen = || color::primary().opacity(opacity::CHOSEN);
    let row = row
        .group()
        .flex_row()
        .items_start()
        .gap(space::S3)
        .min_h(touch_height(size::CONTROL_LARGE))
        .px(space::S4)
        .py(space::S3)
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(move || if on() { color::primary() } else { color::border() })
        .bg(move || if on() { chosen() } else { raised() })
        .shadow(shadow::XS)
        .hover(move |s| s.bg(move || if on() { chosen() } else { color::accent() }))
        .focus_visible(ringed);
    state_transition(row)
}

/// Rings for one answer, boxes for several, or a row of numbered steps.
#[component]
pub fn SurveyQuestion(props: SurveyQuestionProps, cx: Scope<SurveyQuestionEvent>) -> impl IntoElement {
    let (variant, invalid) = (props.variant, props.invalid);
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let several = move || variant.get() == SurveyQuestionVariant::Multi;
    let has = move |i: u32| chosen.with(|c| if several() { c.contains(&i) } else { c.first() == Some(&i) });
    let option = move |i: u32| props.options.with(|o| o.get(i as usize).cloned()).unwrap_or_default();
    let offered = move |i: u32| if variant.get() == SurveyQuestionVariant::Scale { i < STEPS } else { says(&option(i)) };
    let pick = move |i: u32| {
        let several = untracked(several);
        chosen.update(|c| {
            let on = several && c.contains(&i);
            // An index with no answer behind it goes, whether the app set it or the answer went.
            c.retain(|x| several && *x != i && untracked(|| offered(*x)));
            if !on {
                c.push(i);
            }
            c.sort_unstable();
            c.dedup();
        });
        cx.emit(SurveyQuestionEvent::Change(chosen.get_untracked()));
    };
    let offset = animated_value(0.0);
    effect(move || {
        if invalid.get() {
            shake(&offset);
        }
    });
    let medium = Prop::from(Size::Default);
    let (side, line) = (ring(Size::Default).0, ring(Size::Default).1.line_height);
    let words = move |i: u32| option_label(text(move || option(i)), medium, Prop::from(false)).flex_1();
    let one = move |i: u32| {
        let lit = animated_value(if untracked(|| has(i)) { 1.0 } else { 0.0 });
        effect(move || spring(&lit, if has(i) { 1.0 } else { 0.0 }, motion::SNAP));
        let circle = state_transition(view())
            .size(side)
            .items_center()
            .justify_center()
            .rounded(radius::FULL)
            .border(stroke::BORDER)
            .border_color(move || if has(i) { color::primary() } else { color::input() })
            .bg(raised)
            .shadow(shadow::XS)
            .child(view().size(side / 2.0).rounded(radius::FULL).bg(color::primary).bind_transform(TransformKind::Scale, &lit));
        answer_row(nsh_base::radio().checked(move || has(i)).accessibility_label(move || Some(option(i))).on_change(move |_: &bool| pick(i)), move || has(i))
            .child(view().h(line).justify_center().child(circle))
            .child(words(i))
    };
    let any = move |i: u32| {
        let square = check_box(view(), medium, move || has(i), || false, Prop::from(false)).style_when(|| true, |s| s.group_focus_visible(|s| s.ring(space::S0))).child(mark(IconGlyph::Check, move || has(i)));
        answer_row(nsh_base::checkbox().checked(move || has(i)).accessibility_label(move || Some(option(i))).on_change(move |_: &bool| pick(i)), move || has(i))
            .indicator(view().h(line).justify_center().child(square))
            .child(words(i))
    };
    let step = move |i: u32| {
        let on = move || has(i);
        let end = move || if i == 0 { option(0) } else if i + 1 == STEPS { option(1) } else { SharedString::default() };
        let fill = move |rest: fn() -> AdaptiveColor| move || if on() { color::primary() } else { rest() };
        let radio = nsh_base::radio()
            .checked(on)
            .on_change(move |_: &bool| pick(i))
            .accessibility_label(move || Some(SharedString::from(format!("{} {}", i + 1, end()).trim_end().to_string())))
            .flex_1()
            .h(touch_height(size::CONTROL_LARGE))
            .items_center()
            .justify_center()
            .when(i == 0, |s| s.rounded_l(radius::MD))
            .when(i + 1 == STEPS, |s| s.rounded_r(radius::MD))
            .when(i > 0, |s| s.border_l(stroke::BORDER))
            .border_color(color::input)
            .bg(fill(|| AdaptiveColor::TRANSPARENT))
            .text_color(move || if on() { color::primary_foreground() } else { color::foreground() })
            .hover(move |s| s.bg(fill(color::accent)))
            .focus_visible(ringed)
            .child(typeset(text((i + 1).to_string()), text::LABEL).tabular_nums().style_when(on, |s| s.font_weight(FontWeight(text::TITLE.weight))));
        state_transition(radio)
    };
    let set = move || nsh_base::radio_group().accessibility_label(move || Some(props.question.get()));
    let count = move || props.options.with(|o| (0..o.len() as u32).filter(|i| says(&o[*i as usize])).collect::<Vec<_>>());
    let answers = dynamic(move || match variant.get() {
        SurveyQuestionVariant::Single => set().gap(space::S2).child(each(count, |i: &u32| *i, move |i: ReadSignal<u32>, _: ReadSignal<usize>| one(i.get_untracked()))).into_element(),
        SurveyQuestionVariant::Multi => view()
            .role(AccessibilityRole::Group)
            .label(props.question)
            .gap(space::S2)
            .child(each(count, |i: &u32| *i, move |i: ReadSignal<u32>, _: ReadSignal<usize>| any(i.get_untracked())))
            .into_element(),
        SurveyQuestionVariant::Scale => {
            let end = move |i: u32| view().flex_shrink(1.0).child(named(move || option(i), move || typeset(text(move || option(i)), text::BODY).text_color(color::muted_foreground)));
            view()
                .gap(space::S2)
                .child(set().flex_row().rounded(radius::MD).border(stroke::BORDER).border_color(color::input).bg(raised).shadow(shadow::XS).children((0..STEPS).map(step)))
                .child(when(move || says(&option(0)) || says(&option(1)), move || view().flex_row().justify_between().gap(space::S4).child(end(0)).child(end(1))))
                .into_element()
        }
    });
    let over = move || props.progress.with(|p| says(p)) || props.required.with(|r| says(r));
    view()
        .w_full()
        .gap(space::S4)
        .child(
            view()
                .gap(space::S1_5)
                .child(when(over, move || {
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(space::S2)
                        .child(named(move || props.progress.get(), move || typeset(text(props.progress), text::BODY).flex_shrink(1.0).text_color(color::muted_foreground)))
                        .child(when(move || props.required.with(|r| says(r)), move || badge().label(props.required).variant(BadgeVariant::Secondary).size(Size::Small)))
                }))
                .child(typeset(text(props.question), text::TITLE).text_color(color::foreground)),
        )
        .child(view().bind_transform(TransformKind::TranslateX, &offset).child(answers))
        .child(when(move || invalid.get() && props.error.with(|e| says(e)), move || hint_line(text(props.error), Prop::from(true)).role(AccessibilityRole::Alert)))
}
