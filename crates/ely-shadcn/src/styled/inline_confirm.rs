//! 0197 InlineConfirm: a key for an action that cannot be undone, turning in place into its question with confirm and cancel (reference image 7 KILLSWITCH guard, image 2 key bank).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, Size, button,
    styled::{icon::{IconGlyph, icon}, text::typeset},
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of an [`InlineConfirm`]; `danger` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum InlineConfirmVariant {
    /// A vermilion confirm key.
    #[default]
    Danger,
    /// An ink confirm key.
    Plain,
}

/// The props of [`InlineConfirm`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InlineConfirmProps {
    /// The action key.
    pub action: Prop<SharedString>,
    /// The question.
    #[prop(default)]
    pub prompt: Prop<SharedString>,
    /// The confirm key.
    #[prop(default)]
    pub confirm: Prop<SharedString>,
    /// The cancel key.
    #[prop(default)]
    pub cancel: Prop<SharedString>,
    /// The line shown once confirmed.
    #[prop(default)]
    pub done: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<InlineConfirmVariant>,
    /// The keys' height: 32, 40 or 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What an [`InlineConfirm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InlineConfirmEvent {
    /// The confirm key was pressed.
    Confirm,
    /// The cancel key was pressed.
    Cancel,
}

/// Where the control stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Idle,
    Asking,
    Done,
}

/// An inline confirm: the question slides in where the key stood; once confirmed a check stamps in beside the done line.
#[component]
pub fn InlineConfirm(props: InlineConfirmProps, cx: Scope<InlineConfirmEvent>) -> impl IntoElement {
    let danger = move || props.variant.get() == InlineConfirmVariant::Danger;
    let stage = signal(Stage::Idle);
    view().self_start().child(dynamic(move || {
        let enter = animated_value(0.0);
        if !reduce_motion() {
            enter.keyframes([Keyframe::new(space::S4.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
        }
        match stage.get() {
            Stage::Idle => view()
                .bind_transform(TransformKind::TranslateX, &enter)
                .child(button().label(props.action).variant(ButtonVariant::Outline).size(props.size).on_press(move || stage.set(Stage::Asking)))
                .into_element(),
            Stage::Asking => view()
                .accessible(true)
                .role(AccessibilityRole::Group)
                .label(props.prompt)
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(space::S2)
                .pl(space::S3)
                .rounded(radius::KEY)
                .border(stroke::BORDER)
                .border_color(move || if danger() { color::accent() } else { color::foreground() })
                .bg(color::card)
                .bind_transform(TransformKind::TranslateX, &enter)
                .child(typeset(text(props.prompt), text::BODY).text_color(color::foreground))
                .child(button().label(props.cancel).variant(ButtonVariant::Quiet).size(props.size).on_press(move || {
                    stage.set(Stage::Idle);
                    cx.emit(InlineConfirmEvent::Cancel);
                }))
                .child(button().label(props.confirm).variant(move || if danger() { ButtonVariant::Accent } else { ButtonVariant::Primary }).size(props.size).on_press(move || {
                    stage.set(Stage::Done);
                    cx.emit(InlineConfirmEvent::Confirm);
                }))
                .into_element(),
            Stage::Done => {
                let stamp = animated_value(1.0);
                if !reduce_motion() {
                    stamp.keyframes([Keyframe::new(1.6), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
                }
                view()
                    .accessible(true)
                    .role(AccessibilityRole::Alert)
                    .label(props.done)
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .child(view().text_color(color::accent).bind_transform(TransformKind::Scale, &stamp).child(icon().glyph(IconGlyph::Check).size(Size::Small)))
                    .child(typeset(text(props.done), text::LABEL).uppercase().text_color(color::foreground))
                    .into_element()
            }
        }
    }))
}
