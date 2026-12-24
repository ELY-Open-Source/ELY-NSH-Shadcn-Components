//! 0194 Coachmark: a control with a beacon on it and a bubble that explains it, until the user says they have got it.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    styled::{
        button::{ButtonVariant, button, face, height},
        look::{either, named, says},
        popover::Side,
        text::typeset,
    },
    tokens::{color, motion, opacity, radius, space, text},
};

/// The look of a [`Coachmark`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CoachmarkVariant {
    /// A bubble like the app's other popups.
    #[default]
    Default,
    /// A bubble filled in the primary color, to stand out from the page.
    Primary,
}

/// The props of [`Coachmark`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CoachmarkProps {
    /// The label of the control it explains.
    pub target: Prop<SharedString>,
    /// The bubble's title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The explanation.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The label of the button that puts the coachmark away for good.
    #[prop(default)]
    pub dismiss: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CoachmarkVariant>,
}

/// What a [`Coachmark`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CoachmarkEvent {
    /// The control was pressed; until the coachmark is put away this also hides or shows the bubble.
    Press,
    /// The bubble's button was pressed: the bubble and the beacon are gone.
    Dismiss,
}

/// The fill, the title and the body colors of a bubble.
pub(crate) fn colors(primary: bool) -> (AdaptiveColor, AdaptiveColor, AdaptiveColor) {
    if primary {
        (color::primary(), color::primary_foreground(), color::primary_foreground())
    } else {
        (color::popover(), color::popover_foreground(), color::muted_foreground())
    }
}

/// How far the beacon's ring spreads.
const SPREAD: f32 = 2.5;

/// The bubble shows from the start and leaves the page usable; Escape hides it, a press on the control brings it back.
#[component]
pub fn Coachmark(props: CoachmarkProps, cx: Scope<CoachmarkEvent>) -> impl IntoElement {
    let primary = move || props.variant.get() == CoachmarkVariant::Primary;
    let (shown, done) = (signal(true), signal(false));
    let side = Side::new();
    let ring = animated_value(0.0);
    effect(move || {
        if done.get() || reduce_motion() {
            ring.set(0.0);
        } else {
            ring.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).easing(motion::OUT).infinite());
        }
    });
    let beacon = when(
        move || !done.get(),
        move || {
            let dot = || view().absolute().inset(space::S0).rounded(radius::FULL).bg(color::info);
            view()
                .absolute()
                .top(-space::S1)
                .right(-space::S1)
                .size(space::S2)
                .pointer_events(PointerEvents::None)
                .child(dot().bind_transform(TransformKind::Scale, &ring.interpolate(&[0.0, 1.0], &[1.0, SPREAD])).bind_opacity(&ring.interpolate(&[0.0, 1.0], &[opacity::RING, 0.0])))
                .child(dot())
        },
    );
    let trigger = nsh_base::button()
        .accessibility_label(move || Some(props.target.get()))
        .on_press(move || cx.emit(CoachmarkEvent::Press))
        .relative()
        .self_start()
        .max_w(relative(1.0))
        .items_center()
        .justify_center()
        .h(touch_height(height(Size::Default)))
        .min_w(touch_min())
        .px(space::S4);
    let trigger = face(trigger, || ButtonVariant::Outline).child(text(props.target).number_of_lines(1)).child(beacon);
    let bubble = view()
        .role(AccessibilityRole::Dialog)
        .label(move || either(props.title.get(), || props.target.get()))
        .gap(space::S1)
        .p(space::S3)
        .child(when(move || props.title.with(|t| says(t)), move || typeset(text(props.title), text::LABEL).role(AccessibilityRole::Header).text_color(move || colors(primary()).1)))
        .child(when(move || props.body.with(|b| says(b)), move || typeset(text(props.body), text::BODY).text_color(move || colors(primary()).2)))
        .child(
            named(move || props.dismiss.get(), move || {
                view().flex_row().justify_end().pt(space::S2).child(button().label(props.dismiss).variant(move || if primary() { ButtonVariant::Secondary } else { ButtonVariant::Default }).size(Size::Small).on_press(move || {
                    done.set(true);
                    cx.emit(CoachmarkEvent::Dismiss);
                }))
            }),
        );
    nsh_base::popover()
        .max_w(relative(1.0))
        .open(move || Some(shown.get() && !done.get()))
        .on_open_change(move |e: &nsh_base::PopoverEvent| {
            if let nsh_base::PopoverEvent::OpenChange(next, _) = e {
                shown.set(*next);
            }
        })
        .on_position(move |e: &nsh_base::PopoverEvent| {
            if let nsh_base::PopoverEvent::Position(at, ..) = e {
                side.set(*at);
            }
        })
        .close_on_press_outside(false)
        .align(Align::Start)
        .offset(space::S2)
        .margin(space::S4)
        .popup_style(move |s| side.popup(s).w(space::S16 * 4.5).max_w(relative(1.0)).bg(move || colors(primary()).0))
        .popup_starting_style(move |s| side.away(s))
        .popup_ending_style(move |s| side.away(s))
        .trigger(trigger)
        .child(bubble)
}
