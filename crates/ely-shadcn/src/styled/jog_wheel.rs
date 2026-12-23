//! 0308 JogWheel: a platter that turns under a sideways drag; its strobe dots run with the finger, a jog flick coasts on and slows, scrub moves ten frames a notch, and the frame counter rolls on release (reference image 4 knob faces, image 4 LCD readouts).

use std::f32::consts::PI;

use nsh_core::{keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`JogWheel`]; `platter` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum JogWheelVariant {
    /// A bone platter with an ink strobe rim.
    #[default]
    Platter,
    /// An ink platter with a bone strobe rim.
    Ink,
}

/// The props of [`JogWheel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct JogWheelProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The mode names: jog, then scrub.
    #[prop(default)]
    pub modes: Prop<Vec<SharedString>>,
    /// The counter with `{value}`.
    #[prop(default)]
    pub readout: Prop<SharedString>,
    /// The frame shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The mode: 0 jog, 1 scrub.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<JogWheelVariant>,
    /// The platter: 128, 192 or 256 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`JogWheel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum JogWheelEvent {
    /// The platter came to rest on this frame.
    #[args(frame)]
    Change(u32),
    /// Another mode was chosen.
    #[args(index)]
    Mode(u32),
}

/// Strobe dots round the rim.
const DOTS: usize = 48;

fn platter(size: Size) -> f32 {
    match size {
        Size::Small => 2.0 * space::S9.0,
        Size::Default => 3.0 * space::S9.0,
        Size::Large => 4.0 * space::S9.0,
    }
}

/// A jog wheel: one frame per 8 pt of rim travel; arrows step a frame, Shift+arrows ten.
#[component]
pub fn JogWheel(props: JogWheelProps, cx: Scope<JogWheelEvent>) -> impl IntoElement {
    let notch = space::S2.0;
    let travel = animated_value(0.0);
    let base = signal(0.0_f32);
    let (frame, mode, touching) = (signal(props.value.get_untracked()), signal(props.mode.get_untracked()), signal(false));
    effect(move || frame.set(props.value.get()));
    effect(move || mode.set(props.mode.get()));
    let land = move |to: f32, ms: f32| {
        let notches = ((to - base.get_untracked()) / notch).round() as i64;
        let by = notches * if mode.get_untracked() == 1 { 10 } else { 1 };
        let next = (frame.get_untracked() as i64 + by).max(0) as u32;
        base.set(base.get_untracked() + notches as f32 * notch);
        animate(&travel, base.get_untracked(), ms, motion::OUT);
        if next != frame.get_untracked() {
            frame.set(next);
            cx.emit(JogWheelEvent::Change(next));
        }
    };
    let nudge = move |by: f32| {
        let to = base.get_untracked() + by * notch;
        travel.set(to);
        land(to, motion::FAST);
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        for (key, by) in [("right", 1.0), ("left", -1.0), ("shift+right", 10.0), ("shift+left", -10.0)] {
            on_key_with(key, KeyOptions { when: When::NotEditing, repeat: true, ..KeyOptions::default() }, move |_| nudge(by));
        }
    });
    let ink = move || props.variant.get() == JogWheelVariant::Ink;
    let side = move || platter(props.size.get());
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let disc = canvas(move || {
        let (mid, r) = (side() / 2.0, side() / 2.0 - stroke::BORDER.0);
        let angle = travel.mul(1.0 / r);
        let (fill, rim, dot) = if ink() { (color::inverse(), color::card(), color::foreground()) } else { (color::card(), color::inverse(), color::inverse_foreground()) };
        let mut p = Painter::new()
            .fill_color(paint(rim))
            .begin_path()
            .arc(mid, mid, r, 0.0, 2.0 * PI)
            .fill()
            .fill_color(paint(fill))
            .stroke_color(paint(color::foreground()))
            .line_width(stroke::BORDER.0)
            .begin_path()
            .arc(mid, mid, r - space::S4.0, 0.0, 2.0 * PI)
            .fill()
            .stroke();
        p = p.save().translate(mid, mid).rotate(&angle).fill_color(paint(dot));
        for i in 0..DOTS {
            let a = i as f32 * 2.0 * PI / DOTS as f32;
            p = p.fill_rect((r - space::S2.0) * a.cos() - stroke::BORDER.0 / 2.0, (r - space::S2.0) * a.sin() - stroke::BORDER.0 / 2.0, stroke::BORDER.0, stroke::BORDER.0);
        }
        p.fill_color(paint(color::accent()))
            .fill_rect(-space::S1.0 / 2.0, -(r - space::S4.0), space::S1.0, space::S5.0)
            .restore()
            .fill_color(paint(color::muted()))
            .begin_path()
            .arc(mid, mid, space::S5.0, 0.0, 2.0 * PI)
            .fill()
            .stroke()
            .fill_color(paint(color::foreground()))
            .begin_path()
            .arc(mid, mid, space::S1.0, 0.0, 2.0 * PI)
            .fill()
    })
    .size(move || px(side()));
    let wheel = view()
        .relative()
        .accessible(true)
        .role(AccessibilityRole::Adjustable)
        .label(props.label)
        .accessibility_value(move || Some(nsh_core::AccessibilityValue { min: Some(0.0), max: None, now: Some(frame.get() as f32), text: Some(props.readout.get().replace("{value}", &frame.get().to_string()).into()), ..Default::default() }))
        .accessibility_actions(vec![
            nsh_core::AccessibilityActionDef { name: "increment".into(), label: None },
            nsh_core::AccessibilityActionDef { name: "decrement".into(), label: None },
        ])
        .on_accessibility_action(move |name: &str| match name {
            "increment" => nudge(1.0),
            "decrement" => nudge(-1.0),
            _ => {}
        })
        .focusable(true)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .pan_values(Some(&travel), None)
        .on_pan_start(move |_: &PanEvent| touching.set(true))
        .on_pan_end(move |e: &PanEvent| {
            touching.set(false);
            let ended = e.value_x.expect("a jog wheel's pan binds its travel");
            let coast = if mode.get_untracked() == 0 && !reduce_motion() { e.velocity_x * motion::SLOW / 1000.0 / 2.0 } else { 0.0 };
            land(ended + coast, if coast == 0.0 { motion::FAST } else { motion::SLOW });
        })
        .hit_slop(move || touch_slop(nsh_core::Size::new(px(side()), px(side()))))
        .rounded(radius::PILL)
        .border(stroke::FOCUS)
        .border_color(move || if touching.get() { color::accent() } else { AdaptiveColor::TRANSPARENT })
        .focus(|s| s.border_color(color::ring))
        .child(disc);
    let key = move |i: u32| {
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(props.modes.with(|m| m.get(i as usize).cloned().unwrap_or_default())))
            .selected(move || mode.get() == i)
            .on_press(move || {
                mode.set(i);
                cx.emit(JogWheelEvent::Mode(i));
            })
            .flex_row()
            .items_center()
            .gap(space::S1)
            .h(touch_height(size::CONTROL_SMALL))
            .px(space::S2)
            .rounded(radius::MICRO)
            .border(stroke::HAIRLINE)
            .border_color(color::foreground)
            .bg(color::card)
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(view().size(space::S1).bg(move || if mode.get() == i { color::accent() } else { color::led_off() }))
            .child(typeset(text(move || props.modes.with(|m| m.get(i as usize).cloned().unwrap_or_default())), text::MICRO).uppercase().text_color(color::foreground))
    };
    view()
        .items_center()
        .gap(space::S3)
        .child(
            view()
                .px(space::S3)
                .py(space::S1)
                .rounded(radius::MICRO)
                .bg(color::inverse)
                .child(typeset(text(move || props.readout.get().replace("{value}", &format!("{:06}", frame.get()))), text::READOUT).text_color(color::signal)),
        )
        .child(wheel)
        .child(view().flex_row().gap(space::S2).child(key(0)).child(key(1)))
}
