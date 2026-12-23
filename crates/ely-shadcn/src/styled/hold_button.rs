//! 0009 HoldButton: a press held for `motion::HOLD` confirms, its bar filling meanwhile (reference image 2 [HOLD TO CONFIRM]).

use std::time::Duration;

use nsh_core::{AccessibilityActionDef, TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    motion::state_transition,
    styled::{
        button::height,
        icon::{IconGlyph, icon},
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`HoldButton`]; `confirm` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum HoldButtonVariant {
    /// Bone fill, accent bar (image 2 HOLD TO CONFIRM).
    #[default]
    Confirm,
    /// Bone fill, ink bar, a stop glyph (image 2 HOLD TO ERASE).
    Erase,
    /// A round destructive mushroom head for an emergency stop (V17).
    Emergency,
}

/// The props of [`HoldButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HoldButtonProps {
    /// The label, shown upper case.
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<HoldButtonVariant>,
    /// The height: 32, 40 or 48 pt, plus the bar.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses; drawn gray with a dashed border.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`HoldButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HoldButtonEvent {
    /// It was held to the end (or activated by Enter or a screen reader).
    Confirm,
}

/// The radius of the emergency head.
const HEAD: Points = space::S9;

/// A pointer held on it for `motion::HOLD` fills the bar and confirms; let go early and the bar runs back. Enter and a screen reader's activation confirm at once.
#[component]
pub fn HoldButton(props: HoldButtonProps, cx: Scope<HoldButtonEvent>) -> impl IntoElement {
    let variant = props.variant;
    let emergency = move || variant.get() == HoldButtonVariant::Emergency;
    let width = signal(px(0.0));
    let fill = animated_value(0.0);
    let done = signal(false);
    let focused = signal(false);
    let confirm = move || {
        done.set(true);
        fill.set(1.0);
        cx.emit(HoldButtonEvent::Confirm);
        set_timeout(Duration::from_millis(motion::HOLD as u64), move || {
            done.set(false);
            fill.set(0.0);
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
            fill.timing(0.0, if reduce_motion() { motion::INSTANT } else { motion::FAST }, motion::OUT);
        }
    };
    let (bar, glyph) = (
        move || match variant.get() {
            HoldButtonVariant::Confirm => color::accent(),
            HoldButtonVariant::Erase => color::foreground(),
            HoldButtonVariant::Emergency => color::inverse(),
        },
        move || match (done.get(), variant.get()) {
            (true, _) => Some(IconGlyph::Check),
            (false, HoldButtonVariant::Erase) => Some(IconGlyph::Stop),
            (false, _) => None,
        },
    );
    let label = text::LABEL;
    let face = view()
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
        .hit_slop(move || touch_slop(nsh_core::Size::new(width.get(), height(props.size.get()))))
        .justify_center()
        .gap(space::S1)
        .px(space::S3)
        .border(stroke::BORDER)
        .rounded(move || if emergency() { radius::PILL } else { radius::MICRO })
        .size(move || if emergency() { Length::from(HEAD + HEAD) } else { Length::Auto })
        .min_h(move || height(props.size.get()) + space::S2)
        .bg(move || if emergency() { color::destructive() } else { color::card() })
        .border_color(move || if emergency() { color::inverse() } else { color::border() })
        .text_color(move || if emergency() { color::inverse_foreground() } else { color::card_foreground() })
        .font_family(label.font)
        .font_weight(FontWeight(label.weight))
        .text_size(label.size)
        .line_height(label.line_height)
        .uppercase()
        .focus(|s| s.border_color(color::ring))
        .disabled_style(|s| s.bg(color::background).border(stroke::HAIRLINE).border_dashed().border_color(color::disabled).text_color(color::disabled))
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_center()
                .gap(space::S2)
                .child(text(props.label).number_of_lines(2).flex_shrink(1.0).min_w(space::S0).text_center().flex_grow(move || if emergency() { 0.0_f32 } else { 1.0 }))
                .child(dynamic(move || glyph().map(|g| icon().glyph(g).size(Size::Small)))),
        )
        .child(
            view()
                .h(space::S1)
                .bg(color::muted)
                .overflow_hidden()
                .child(view().size_full().bg(bar).origin_left().bind_transform(TransformKind::ScaleX, &fill)),
        );
    state_transition(face)
}
