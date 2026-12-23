//! 0082 Toast: a notice that rises in at the screen's bottom right with a countdown rule draining under it, an action key and a dismiss key; a swipe sends it away (reference image 6 agent notices, image 2 HOLD TIMEOUT bar).

use std::time::Duration;

use nsh_base::{Anchor, ToastTransitionStatus};
use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::{duration, animate},
    styled::{
        button::{ButtonVariant, button},
        icon_button::{IconButtonVariant, icon_button},
        icon::IconGlyph,
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`Toast`]; `ink` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ToastVariant {
    /// Ink card, bone type, vermilion countdown.
    #[default]
    Ink,
    /// Card in a hairline frame, ink countdown.
    Outline,
    /// Alias 0193 Snackbar: one ink line at the bottom centre: the message in `title`, its action, no dismiss key.
    Snack,
}

/// The props of [`Toast`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToastProps {
    /// Shown: the app sets it to raise the notice; the notice closes itself after its countdown.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The title, shown upper case.
    pub title: Prop<SharedString>,
    /// The line under it.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The action key's legend; empty shows no key.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// What screen readers call the dismiss key.
    #[prop(default)]
    pub dismiss: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ToastVariant>,
}

/// What a [`Toast`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToastEvent {
    /// The action key was pressed.
    Action,
    /// It closed: the countdown ran out, or a press or a swipe dismissed it.
    Close,
}

/// How long it stays: four hold timeouts (image 2 HOLD TIMEOUT 1200ms).
const LIFE: f32 = motion::HOLD * 4.0;

/// A notice read out as it shows; it rises over `BASE`, its rule drains over its life, it fades out over `BASE`.
#[component]
pub fn Toast(props: ToastProps, cx: Scope<ToastEvent>) -> impl IntoElement {
    let ink = move || props.variant.get() != ToastVariant::Outline;
    let snack = move || props.variant.get() == ToastVariant::Snack;
    let status = signal(None::<ToastTransitionStatus>);
    let (life, round) = (animated_value(1.0), signal(0_u32));
    let close = move || {
        if status.get_untracked() != Some(ToastTransitionStatus::Present) {
            return;
        }
        status.set(Some(ToastTransitionStatus::Ending));
        set_timeout(Duration::from_millis(motion::BASE as u64), move || {
            cx.emit(ToastEvent::Close);
            status.set(None);
        });
    };
    effect(move || {
        if props.open.get() && status.get_untracked().is_none() {
            status.set(Some(ToastTransitionStatus::Starting));
            set_timeout(Duration::from_millis(motion::FAST as u64), move || status.set(Some(ToastTransitionStatus::Present)));
            life.set(1.0);
            animate(&life, 0.0, LIFE, motion::LINEAR);
            let this = round.get_untracked() + 1;
            round.set(this);
            set_timeout(Duration::from_millis(LIFE as u64), move || {
                if round.get_untracked() == this {
                    close();
                }
            });
        }
    });
    let Easing::Bezier(x1, y1, x2, y2) = motion::OUT else {
        unreachable!("motion::OUT is a cubic Bézier")
    };
    let card = move || {
        nsh_base::toast()
            .transition_status(move || status.get().unwrap_or(ToastTransitionStatus::Ending))
            .accessibility_label(move || Some(SharedString::from(format!("{} {}", props.title.get(), props.body.get()))))
            .on_dismiss_request(close)
            .starting_class(Some(SharedString::from("opacity-0 translate-y-4")))
            .ending_class(Some(SharedString::from("opacity-0")))
            .transition()
            .duration(duration(motion::BASE))
            .ease_bezier(x1, y1, x2, y2)
            .w(move || if snack() { space::S9 * 7.0 } else { space::S9 * 5.0 })
            .max_w(relative(1.0))
            .rounded(radius::MICRO)
            .border(stroke::BORDER)
            .border_color(color::foreground)
            .bg(move || if ink() { color::inverse() } else { color::card() })
            .overflow_hidden()
            .child(
                view()
                    .flex_row()
                    .items_start()
                    .gap(space::S3)
                    .p(space::S3)
                    .child(
                        view()
                            .flex_grow(1.0)
                            .flex_shrink(1.0)
                            .gap(space::S1)
                            .child(typeset(text(props.title), text::LABEL).text_color(move || if ink() { color::inverse_foreground() } else { color::foreground() }))
                            .child(typeset(text(props.body), text::BODY).text_color(move || if ink() { color::inverse_foreground() } else { color::muted_foreground() }).style_when(move || props.body.with(|b| b.is_empty()), |s| s.hidden())),
                    )
                    .child(dynamic(move || {
                        (!props.action.with(|a| a.is_empty())).then(|| {
                            button().label(props.action).variant(if ink() { ButtonVariant::Accent } else { ButtonVariant::Outline }).size(Size::Small).on_press(move || {
                                cx.emit(ToastEvent::Action);
                                close();
                            })
                        })
                    }))
                    .child(view().style_when(snack, |s| s.hidden()).child(icon_button().glyph(IconGlyph::Close).label(props.dismiss).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(close))),
            )
            .child(view().w_full().h(stroke::BORDER).bg(move || if ink() { color::inverse_accent() } else { color::foreground() }).origin_left().bind_transform(TransformKind::ScaleX, &life))
    };
    let shown = computed(move || status.get().is_some());
    dynamic(move || shown.get().then(|| nsh_base::toast_stack().placement(move || if snack() { Anchor::BottomCenter } else { Anchor::BottomRight }).p(space::S4).child(card())))
}
