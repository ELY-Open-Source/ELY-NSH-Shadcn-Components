//! 0125 FormWizard: a form in steps, a step indicator over the current step's fields, back and next at its foot.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, StepIndicatorVariant, button, step_indicator,
    styled::{look::{self, says}, text::typeset},
    tokens::{color, motion, space, text},
};

/// The look of a [`FormWizard`]; `stops` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FormWizardVariant {
    /// Every step named under its ring.
    #[default]
    Stops,
    /// The steps' numbers in their rings, the current one's name over its fields: for many steps or long names.
    Numbered,
}

/// The props of [`FormWizard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormWizardProps {
    /// The steps' names, in order.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// The current step's index; the wizard keeps where its buttons went until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The label of the button to the next step; empty shows no button.
    pub next: Prop<SharedString>,
    /// The label of the button to the step before, which takes no presses on the first step; empty shows no button.
    pub back: Prop<SharedString>,
    /// The last step's label in place of `next`; empty shows no button.
    pub finish: Prop<SharedString>,
    /// What screen readers say for a step: `{n}`, `{total}` and `{name}`.
    pub step_label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FormWizardVariant>,
    /// The current step's fields, 24 pt apart.
    pub children: Prop<Children>,
}

/// What a [`FormWizard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FormWizardEvent {
    /// Back or next went to another step: its index.
    #[args(index)]
    Change(u32),
    /// The last step's button was pressed.
    Finish,
}

/// How far the fields of a new step come from.
const AWAY: f32 = space::S4.0;

/// The fields of a new step slide in from the side it lies on.
#[component]
pub fn FormWizard(props: FormWizardProps, cx: Scope<FormWizardEvent>) -> impl IntoElement {
    let asked = signal(props.value.get_untracked());
    effect(move || asked.set(props.value.get()));
    let any = move || props.steps.with(|s| !s.is_empty());
    let last = move || props.steps.with(Vec::len).saturating_sub(1) as u32;
    let at = computed(move || asked.get().min(last()));
    let slide = animated_value(0.0);
    let from = stored(at.get_untracked());
    effect(move || {
        let now = at.get();
        let was = from.replace(now);
        if now != was && !reduce_motion() {
            slide.keyframes([Keyframe::new(if now > was { AWAY } else { -AWAY }), Keyframe::new(0.0)], KeyframeTiming::new(motion::SLOW).easing(motion::OUT));
        }
    });
    let go = move |to: u32| {
        asked.set(to);
        cx.emit(FormWizardEvent::Change(to));
    };
    let numbered = move || props.variant.get() == FormWizardVariant::Numbered;
    let steps = step_indicator()
        .items(props.steps)
        .value(Prop::bind(move || at.get()))
        .step_label(props.step_label)
        .complete("")
        .current("")
        .upcoming("")
        .variant(Prop::bind(move || if numbered() { StepIndicatorVariant::Numbered } else { StepIndicatorVariant::Stops }));
    let name = move || props.steps.with(|s| s.get(at.get() as usize).cloned().unwrap_or_default());
    let fields = view()
        .gap(space::S6)
        .bind_opacity(&slide.interpolate(&[-AWAY, 0.0, AWAY], &[0.0, 1.0, 0.0]))
        .bind_transform(TransformKind::TranslateX, &slide)
        .child(when(move || numbered() && says(&name()), move || typeset(text(name), text::TITLE).role(AccessibilityRole::Header).text_color(color::foreground)))
        .child(props.children);
    let back = when(move || any() && props.back.with(|b| says(b)), move || {
        button().label(props.back).variant(ButtonVariant::Outline).disabled(Prop::bind(move || at.get() == 0)).on_press(move || go(at.get_untracked().saturating_sub(1)))
    });
    let onward = move || if !any() { SharedString::default() } else if at.get() == last() { props.finish.get() } else { props.next.get() };
    let next = look::named(onward, move || button()
        .label(Prop::bind(onward))
        .on_press(move || if untracked(|| at.get() == last()) { cx.emit(FormWizardEvent::Finish) } else { go(at.get_untracked() + 1) }));
    view()
        .w_full()
        .gap(space::S8)
        .child(steps)
        .child(fields)
        .child(view().flex_row().flex_wrap().gap(space::S3).child(back).child(view().ml(auto()).max_w(relative(1.0)).child(next)))
}
