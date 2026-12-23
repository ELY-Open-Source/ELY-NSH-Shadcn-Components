//! 0182 AlertDialog: a question that must be answered before work goes on, a confirm and a cancel key, no backdrop dismissal (reference image 2 DELETE RECORD, image 7 hazard ladder).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, button,
    styled::{dialog::hatched, text::typeset},
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of an [`AlertDialog`]; `confirm` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AlertDialogVariant {
    /// An ink confirm key.
    #[default]
    Confirm,
    /// A hazard ladder over the title and a vermilion confirm key.
    Danger,
}

/// The props of [`AlertDialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDialogProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The question's heading.
    pub title: Prop<SharedString>,
    /// What answering does.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The confirm key.
    #[prop(default)]
    pub confirm: Prop<SharedString>,
    /// The cancel key.
    #[prop(default)]
    pub cancel: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AlertDialogVariant>,
}

/// What an [`AlertDialog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlertDialogEvent {
    /// The confirm key was pressed.
    Confirm,
    /// The cancel key, Escape or the back button answered no.
    Cancel,
}

/// An alert dialog: the panel drops one step in; on danger the hazard ladder slides across once.
#[component]
pub fn AlertDialog(props: AlertDialogProps, cx: Scope<AlertDialogEvent>) -> impl IntoElement {
    let danger = move || props.variant.get() == AlertDialogVariant::Danger;
    when(
        move || props.open.get(),
        move || {
            let (drop, slide) = (animated_value(0.0), animated_value(0.0));
            if !reduce_motion() {
                drop.keyframes([Keyframe::new(-space::S4.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
                slide.keyframes([Keyframe::new(-space::S6.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::SLOW).easing(motion::OUT));
            }
            let ladder = view()
                .h(space::S2)
                .overflow_hidden()
                .bg(color::accent)
                .style_when(move || !danger(), |s| s.hidden())
                .child(view().flex_row().gap(space::S3).w(space::S9 * 12.0).bind_transform(TransformKind::TranslateX, &slide).children((0..24).map(|_| view().w(space::S3).h(space::S2).bg(color::foreground))));
            let panel = view()
                .w_full()
                .max_w(space::S9 * 6.0)
                .rounded(radius::STANDARD)
                .border(stroke::BORDER)
                .border_color(move || if danger() { color::accent() } else { color::foreground() })
                .bg(color::card)
                .overflow_hidden()
                // Swallows presses so they do not reach the backdrop; neither a Tab stop nor an element screen readers meet.
                .focusable(false)
                .accessible(false)
                .on_press(|| {})
                .bind_transform(TransformKind::TranslateY, &drop)
                .child(ladder)
                .child(
                    view()
                        .p(space::S5)
                        .gap(space::S3)
                        .child(typeset(text(props.title), text::TITLE).uppercase().role(AccessibilityRole::Header).text_color(color::card_foreground))
                        .child(typeset(text(props.body), text::BODY).text_color(color::muted_foreground)),
                )
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .justify_end()
                        .gap(space::S2)
                        .px(space::S5)
                        .py(space::S4)
                        .border_t(stroke::HAIRLINE)
                        .border_color(color::border)
                        .child(button().label(props.cancel).variant(ButtonVariant::Outline).on_press(move || cx.emit(AlertDialogEvent::Cancel)))
                        .child(button().label(props.confirm).variant(move || if danger() { ButtonVariant::Accent } else { ButtonVariant::Primary }).on_press(move || cx.emit(AlertDialogEvent::Confirm))),
                );
            nsh_base::dialog()
                .label(props.title)
                .role(AccessibilityRole::AlertDialog)
                .close_on_backdrop_press(false)
                .animation(move || if reduce_motion() { ModalAnimation::None } else { ModalAnimation::Fade })
                .on_cancel(move || cx.emit(AlertDialogEvent::Cancel))
                .child(view().flex_1().items_center().justify_center().p(space::S4).child(hatched()).child(panel))
        },
    )
}
