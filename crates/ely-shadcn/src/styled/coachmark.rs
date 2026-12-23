//! 0194 Coachmark: a beacon on one control and a bubble on a leader line under it explaining it, the page still usable, until it is acknowledged (reference image 1 callout leaders, image 2 status lamps).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, Size, button,
    adaptive::touch_height,
    motion::state_transition,
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`Coachmark`]; `card` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CoachmarkVariant {
    /// A card bubble ruled in ink.
    #[default]
    Card,
    /// An ink bubble with bone type.
    Ink,
}

/// The props of [`Coachmark`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CoachmarkProps {
    /// The control it explains: its visible name.
    pub target: Prop<SharedString>,
    /// The bubble's title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The explanation.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The acknowledge key.
    #[prop(default)]
    pub dismiss: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CoachmarkVariant>,
}

/// What a [`Coachmark`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CoachmarkEvent {
    /// The control was pressed; it also shows or hides the bubble.
    Press,
    /// The acknowledge key was pressed.
    Dismiss,
}

/// A coachmark: a vermilion ring widens and fades from the beacon on a loop until the bubble is acknowledged.
#[component]
pub fn Coachmark(props: CoachmarkProps, cx: Scope<CoachmarkEvent>) -> impl IntoElement {
    let ink = move || props.variant.get() == CoachmarkVariant::Ink;
    let shown = signal(true);
    let done = signal(false);
    let ring = animated_value(0.0);
    effect(move || {
        if !done.get() && !reduce_motion() {
            ring.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).easing(motion::OUT).infinite());
        } else {
            ring.set(0.0);
        }
    });
    let rise = animated_value(0.0);
    effect(move || {
        if shown.get() && !reduce_motion() {
            rise.keyframes([Keyframe::new(space::S2.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
        }
    });
    let hidden = move || !shown.get() || done.get();
    let control = state_transition(nsh_base::button())
        .accessibility_label(move || Some(props.target.get()))
        .on_press(move || {
            shown.update(|v| *v = !*v);
            cx.emit(CoachmarkEvent::Press);
        })
        .relative()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .self_start()
        .h(touch_height(size::CONTROL))
        .px(space::S3)
        .rounded(radius::KEY)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .hover(|s| s.bg(color::muted))
        .focus_visible(|s| s.border_color(color::ring))
        .child(typeset(text(props.target), text::LABEL).uppercase().text_color(color::foreground))
        .child(
            view()
                .absolute()
                .top(-space::S2)
                .right(-space::S2)
                .size(space::S4)
                .items_center()
                .justify_center()
                .style_when(move || done.get(), |s| s.hidden())
                .child(view().absolute().inset(space::S0).rounded(radius::PILL).border(stroke::BORDER).border_color(color::accent).bind_transform(TransformKind::Scale, &ring.interpolate(&[0.0, 1.0], &[0.5, 1.6])).bind_opacity(&ring.interpolate(&[0.0, 1.0], &[1.0, 0.0])))
                .child(view().size(space::S2).rounded(radius::PILL).bg(color::accent)),
        );
    view()
        .self_start()
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .min_h(auto())
        .child(control)
        .child(view().ml(space::S4).w(stroke::HAIRLINE).h(space::S3).bg(color::accent).style_when(hidden, |s| s.hidden()))
        .child(
            view()
                .accessible(true)
                .role(AccessibilityRole::Dialog)
                .label(props.title)
                .w(space::S9 * 5.0)
                .max_w(relative(1.0))
                .gap(space::S2)
                .p(space::S3)
                .rounded(radius::MICRO)
                .border(stroke::BORDER)
                .border_color(color::foreground)
                .bg(move || if ink() { color::foreground() } else { color::card() })
                .style_when(hidden, |s| s.hidden())
                .bind_opacity(&rise.interpolate(&[0.0, 1.0], &[1.0, 0.0]))
                .bind_transform(TransformKind::TranslateY, &rise)
                .child(typeset(text(props.title), text::LABEL).uppercase().role(AccessibilityRole::Header).text_color(move || if ink() { color::background() } else { color::foreground() }))
                .child(typeset(text(props.body), text::BODY).text_color(move || if ink() { color::background() } else { color::muted_foreground() }))
                .child(view().self_end().child(button().label(props.dismiss).variant(ButtonVariant::Accent).size(Size::Small).on_press(move || {
                    done.set(true);
                    cx.emit(CoachmarkEvent::Dismiss);
                }))),
        )
}
