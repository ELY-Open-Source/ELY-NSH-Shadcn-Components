//! 0125 FormWizard: a form in steps, the step track over the current step's fields and the back and next keys (reference image 2 sequencer steps, image 3 form blocks).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, StepIndicatorVariant, button,
    styled::text::typeset,
    step_indicator,
    tokens::{color, motion, space, stroke, text},
};

/// The look of a [`FormWizard`]; `stops` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FormWizardVariant {
    /// Square stops named under the track.
    #[default]
    Stops,
    /// Numbered stops, the current step's name in the readout alone.
    Numbered,
}

/// The props of [`FormWizard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormWizardProps {
    /// The steps' names, upper case.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// The current step from 0; the wizard keeps where the keys take it until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The next key's label.
    pub next: Prop<SharedString>,
    /// The back key's label.
    pub back: Prop<SharedString>,
    /// The last step's key label.
    pub finish: Prop<SharedString>,
    /// What screen readers hear on a stop: `{n}`, `{total}` and `{name}` are filled in.
    pub step_label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FormWizardVariant>,
    /// The current step's fields.
    pub children: Prop<Children>,
}

/// What a [`FormWizard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FormWizardEvent {
    /// Back or next moved to this step.
    #[args(index)]
    Change(u32),
    /// The last step's key was pressed.
    Finish,
}

/// A stepped form; the fields slide in from the side the step came from over `SLOW`.
#[component]
pub fn FormWizard(props: FormWizardProps, cx: Scope<FormWizardEvent>) -> impl IntoElement {
    let at = signal(props.value.get_untracked());
    effect(move || at.set(props.value.get()));
    let count = move || props.steps.with(Vec::len).max(1) as u32;
    let last = move || at.get() + 1 >= count();
    let slide = animated_value(0.0);
    let from = signal(at.get_untracked());
    effect(move || {
        let now = at.get();
        let was = from.get_untracked();
        from.set(now);
        if now != was && !reduce_motion() {
            let side = if now > was { space::S8.0 } else { -space::S8.0 };
            slide.keyframes([Keyframe::new(side), Keyframe::new(0.0)], KeyframeTiming::new(motion::SLOW).easing(motion::OUT));
        }
    });
    let shown = slide.interpolate(&[-space::S8.0, 0.0, space::S8.0], &[0.0, 1.0, 0.0]);
    let go = move |to: u32| {
        at.set(to);
        cx.emit(FormWizardEvent::Change(to));
    };
    view()
        .w_full()
        .gap(space::S4)
        .child(
            step_indicator()
                .items(props.steps)
                .value(Prop::bind(move || at.get()))
                .step_label(props.step_label)
                .complete("")
                .current("")
                .upcoming("")
                .variant(Prop::bind(move || if props.variant.get() == FormWizardVariant::Numbered { StepIndicatorVariant::Numbered } else { StepIndicatorVariant::Stops })),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .pb(space::S2)
                .border_b(stroke::BORDER)
                .border_color(color::foreground)
                .child(typeset(text(move || format!("{:02}/{:02}", at.get() + 1, count())), text::CAPTION).text_color(color::primary))
                .child(typeset(text(move || props.steps.with(|s| s.get(at.get() as usize).cloned().unwrap_or_default())).number_of_lines(1), text::TITLE)),
        )
        .child(view().gap(space::S3).bind_opacity(&shown).bind_transform(TransformKind::TranslateX, &slide).child(props.children))
        .child(
            view()
                .flex_row()
                .justify_between()
                .gap(space::S3)
                .child(
                    button()
                        .label(props.back)
                        .variant(ButtonVariant::Quiet)
                        .disabled(Prop::bind(move || at.get() == 0))
                        .on_press(move || go(at.get_untracked().saturating_sub(1))),
                )
                .child(
                    button()
                        .label(Prop::bind(move || if last() { props.finish.get() } else { props.next.get() }))
                        .variant(Prop::bind(move || if last() { ButtonVariant::Accent } else { ButtonVariant::Primary }))
                        .on_press(move || if last() { cx.emit(FormWizardEvent::Finish) } else { go(at.get_untracked() + 1) }),
                ),
        )
}
