//! 0009 HoldButton: a button that confirms once it has been held down, filling from the left meanwhile.

use std::time::Duration;

use nsh_core::{AccessibilityActionDef, TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_min, live_slop},
    motion::{animate, spring, state_transition},
    styled::{
        button::{ButtonVariant, colors, height},
        icon::{IconGlyph, icon},
        look::{dimmed, raised, ringed},
        text::typeset,
    },
    tokens::{color, motion, radius, shadow, size, space, stroke, text},
};

/// The look of a [`HoldButton`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum HoldButtonVariant {
    /// Fills in the primary color.
    #[default]
    Default,
    /// Fills in the destructive color: deletes or cannot be undone.
    Destructive,
}

/// The props of [`HoldButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HoldButtonProps {
    /// The label; it tells the user to hold.
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<HoldButtonVariant>,
    /// The height: 32, 36 or 40 pt; a label of two lines makes it taller.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`HoldButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HoldButtonEvent {
    /// It was held to the end (or activated by Enter or a screen reader).
    Confirm,
}

/// A pointer held on it for `motion::HOLD` fills it and confirms with a check; let go early and the fill runs back. Enter and a screen reader's activation confirm at once.
#[component]
pub fn HoldButton(props: HoldButtonProps, cx: Scope<HoldButtonEvent>) -> impl IntoElement {
    let destructive = move || props.variant.get() == HoldButtonVariant::Destructive;
    let width = signal(px(0.0));
    let (fill, check) = (animated_value(0.0), animated_value(0.0));
    let (done, focused) = (signal(false), signal(false));
    effect(move || spring(&check, if done.get() { 1.0 } else { 0.0 }, motion::SNAP));
    let confirm = move || {
        done.set(true);
        fill.set(1.0);
        cx.emit(HoldButtonEvent::Confirm);
        set_timeout(Duration::from_millis(motion::HOLD as u64), move || {
            done.set(false);
            animate(&fill, 0.0, motion::BASE, motion::OUT);
        });
    };
    effect(move || {
        if focused.get() && !props.disabled.get() {
            on_key_with("enter", KeyOptions { when: When::NotEditing, for_focus: true, ..KeyOptions::default() }, move |_| confirm());
        }
    });
    let hold = move || {
        if props.disabled.get_untracked() || done.get_untracked() {
            return;
        }
        let easing = if reduce_motion() { motion::steps(4) } else { motion::LINEAR };
        let end = fill.timing(1.0, motion::HOLD, easing);
        spawn(async move {
            if end.await {
                confirm();
            }
        });
    };
    let release = move || {
        if !done.get_untracked() {
            animate(&fill, 0.0, motion::BASE, motion::OUT);
        }
    };
    let words = move || {
        typeset(text(props.label), text::LABEL).number_of_lines(2).text_center().px(move || match props.size.get() {
            Size::Small => space::S3,
            Size::Default => space::S4,
            Size::Large => space::S6,
        })
    };
    let filled = move || colors(if destructive() { ButtonVariant::Destructive } else { ButtonVariant::Default });
    // The fill slides in with its own copy of the label held still inside it, so the words change color where it passes.
    let sweep = dynamic(move || {
        let along = width.get().0;
        view()
            .absolute()
            .inset(space::S0)
            .overflow_hidden()
            .bg(move || filled().0)
            .text_color(move || filled().2)
            .bind_transform(TransformKind::TranslateX, &fill.interpolate(&[0.0, 1.0], &[-along, 0.0]))
            .child(
                view()
                    .absolute()
                    .inset(space::S0)
                    .items_center()
                    .justify_center()
                    .bind_transform(TransformKind::TranslateX, &fill.interpolate(&[0.0, 1.0], &[along, 0.0]))
                    .child(words().bind_opacity(&check.interpolate(&[0.0, 1.0], &[1.0, 0.0])))
                    .child(view().absolute().bind_opacity(&check).bind_transform(TransformKind::Scale, &check).child(icon().glyph(IconGlyph::Check).size(Size::Small))),
            )
    });
    let button = view()
        .role(AccessibilityRole::Button)
        .label(props.label)
        .accessibility_actions(vec![AccessibilityActionDef { name: "activate".into(), label: None }])
        .on_accessibility_action(move |name: &str| {
            if name == "activate" && !props.disabled.get_untracked() {
                confirm();
            }
        })
        .disabled(props.disabled)
        .focusable(move || !props.disabled.get())
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press_down(hold)
        .on_press_up(release)
        .on_layout(move |frame: &Bounds<Points>| width.set(frame.size.width))
        .hit_slop(move || live_slop(props.disabled.get(), nsh_core::Size::new(size::TOUCH_MIN, height(props.size.get()))))
        .min_w(touch_min())
        .items_center()
        .justify_center()
        .min_h(move || height(props.size.get()))
        .py(space::S1)
        .rounded(radius::MD)
        .border(stroke::BORDER)
        .border_color(color::input)
        .bg(raised)
        .shadow(shadow::XS)
        .text_color(move || if destructive() { color::destructive() } else { color::foreground() })
        .focus_visible(ringed)
        .disabled_style(dimmed)
        .child(words())
        .child(
            view()
                .absolute()
                .inset(-stroke::BORDER)
                .rounded(radius::MD)
                .overflow_hidden()
                .pointer_events(PointerEvents::None)
                .accessibility_elements_hidden(true)
                .child(sweep),
        );
    state_transition(button)
}
