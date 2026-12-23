//! 0190 Notification: one event worth knowing about, its time, its lamp while unread and up to two actions (reference image 6 agent notices, image 2 status lamps).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, IconButtonVariant, Size, button, icon_button,
    motion::animate,
    styled::{icon::IconGlyph, text::typeset},
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`Notification`]; `card` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum NotificationVariant {
    /// A card with a severity rail down its leading edge.
    #[default]
    Card,
    /// A flat row ruled under, for lists.
    Row,
}

/// The props of [`Notification`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NotificationProps {
    /// What happened.
    pub title: Prop<SharedString>,
    /// The detail.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// When.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// The action keys, at most two; the first is the main one.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// What screen readers hear on the dismiss key; empty shows none.
    #[prop(default)]
    pub dismiss: Prop<SharedString>,
    /// What screen readers hear on the unread lamp.
    #[prop(default)]
    pub unread: Prop<SharedString>,
    /// The unread lamp is lit.
    #[prop(default)]
    pub lit: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<NotificationVariant>,
}

/// What a [`Notification`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NotificationEvent {
    /// An action key was pressed: its index.
    #[args(index)]
    Action(u32),
    /// The dismiss key was pressed.
    Dismiss,
}

/// A notification: it slides in from the trailing side; the unread lamp breathes until it goes out.
#[component]
pub fn Notification(props: NotificationProps, cx: Scope<NotificationEvent>) -> impl IntoElement {
    let row = move || props.variant.get() == NotificationVariant::Row;
    let slide = animated_value(0.0);
    if !reduce_motion() {
        slide.keyframes([Keyframe::new(space::S6.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
    }
    let breathe = animated_value(1.0);
    effect(move || {
        if props.lit.get() && !reduce_motion() {
            breathe.keyframes([Keyframe::new(1.0), Keyframe::new(0.35), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).easing(motion::OUT).infinite());
        } else {
            animate(&breathe, 1.0, motion::FAST, motion::OUT);
        }
    });
    let action = move |i: usize| {
        let name = move || props.actions.with(|a| a.get(i).cloned().unwrap_or_default());
        view().style_when(move || name().is_empty(), |s| s.hidden()).child(
            button()
                .label(Prop::bind(name))
                .variant(if i == 0 { ButtonVariant::Primary } else { ButtonVariant::Quiet })
                .size(Size::Small)
                .on_press(move || cx.emit(NotificationEvent::Action(i as u32))),
        )
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Alert)
        .label(props.title)
        .w_full()
        .flex_row()
        .bg(move || if row() { AdaptiveColor::TRANSPARENT } else { color::card() })
        .rounded(move || if row() { radius::NONE } else { radius::STANDARD })
        .border(move || if row() { space::S0 } else { stroke::BORDER })
        .border_b(stroke::BORDER)
        .border_color(move || if row() { color::border() } else { color::foreground() })
        .overflow_hidden()
        .bind_transform(TransformKind::TranslateX, &slide)
        .child(view().w(stroke::FOCUS).bg(move || if props.lit.get() { color::accent() } else { color::border() }).style_when(row, |s| s.hidden()))
        .child(
            view()
                .flex_1()
                .gap(space::S2)
                .p(space::S3)
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(space::S2)
                        .child(
                            view()
                                .accessible(true)
                                .label(props.unread)
                                .size(space::S2)
                                .rounded(radius::PILL)
                                .bg(color::accent)
                                .bind_opacity(&breathe)
                                .style_when(move || !props.lit.get(), |s| s.hidden()),
                        )
                        .child(typeset(text(props.title), text::LABEL).uppercase().flex_1().text_color(color::foreground))
                        .child(typeset(text(props.time), text::MICRO).uppercase().text_color(color::muted_foreground))
                        .child(view().style_when(move || props.dismiss.with(|d| d.is_empty()), |s| s.hidden()).child(icon_button().glyph(IconGlyph::Close).label(props.dismiss).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(NotificationEvent::Dismiss)))),
                )
                .child(typeset(text(props.body), text::BODY).text_color(color::muted_foreground))
                .child(view().flex_row().gap(space::S2).style_when(move || props.actions.with(Vec::is_empty), |s| s.hidden()).child(action(0)).child(action(1))),
        )
}
