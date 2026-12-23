//! 0323 LedRing: fifteen LEDs on a 270 degree arc around an encoder readout; single, fill and spread modes light them as the level glides (reference image 2 lamp rings, image 4 readout).

use std::f32::consts::PI;

use nsh_core::{keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of an [`LedRing`]; `signal` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LedRingVariant {
    /// Signal LEDs on a bone face.
    #[default]
    Signal,
    /// Accent LEDs on an ink face.
    Ink,
}

/// The props of [`LedRing`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LedRingProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The single, fill and spread mode names.
    #[prop(default)]
    pub modes: Prop<Vec<SharedString>>,
    /// The level, 0 to 1.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The mode: 0 single, 1 fill, 2 spread.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// The readout with `{value}` as a percent.
    #[prop(default)]
    pub readout: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LedRingVariant>,
    /// The ring diameter: 64, 96 or 128 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What an [`LedRing`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LedRingEvent {
    /// The arrow keys moved the level by one LED.
    #[args(value)]
    Change(f32),
    /// A press chose the next mode.
    #[args(index)]
    Mode(u32),
}

/// LEDs on the ring.
const LEDS: usize = 15;
/// Half the arc in degrees.
const ARC: f32 = 135.0;

/// The level span over which LED `i` of `mode` lights, as interpolation stops and opacities.
fn lights(mode: u32, i: usize) -> (Vec<f32>, Vec<f32>) {
    let (step, at) = (1.0 / (LEDS - 1) as f32, i as f32 / (LEDS - 1) as f32);
    match mode {
        0 => (vec![at - step, at, at + step], vec![0.0, 1.0, 0.0]),
        2 => {
            let reach = (at - 0.5).abs() * 2.0;
            (vec![reach - step, reach], vec![0.0, 1.0])
        }
        _ => (vec![at - step / 2.0, at], vec![0.0, 1.0]),
    }
}

/// An LED ring: a press steps the mode, the arrow keys step the level.
#[component]
pub fn LedRing(props: LedRingProps, cx: Scope<LedRingEvent>) -> impl IntoElement {
    let wide = move || match props.size.get() {
        Size::Small => space::S9.0,
        Size::Default => space::S9.0 * 1.5,
        Size::Large => space::S9.0 * 2.0,
    };
    let ink = move || props.variant.get() == LedRingVariant::Ink;
    let (at, mode) = (signal(props.value.get_untracked().clamp(0.0, 1.0)), signal(props.mode.get_untracked() % 3));
    effect(move || at.set(props.value.get().clamp(0.0, 1.0)));
    effect(move || mode.set(props.mode.get() % 3));
    let level = animated_value(at.get_untracked());
    effect(move || animate(&level, at.get(), motion::SLOW, motion::OUT));
    let nudge = move |by: f32| {
        let to = ((at.get_untracked() * (LEDS - 1) as f32).round() + by).clamp(0.0, (LEDS - 1) as f32) / (LEDS - 1) as f32;
        at.set(to);
        cx.emit(LedRingEvent::Change(to));
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("up", keys.clone(), move |_| nudge(1.0));
        on_key_with("right", keys.clone(), move |_| nudge(1.0));
        on_key_with("down", keys.clone(), move |_| nudge(-1.0));
        on_key_with("left", keys.clone(), move |_| nudge(-1.0));
    });
    let name = move || props.modes.with(|m| m.get(mode.get() as usize).cloned().unwrap_or_default());
    let readout = move || props.readout.get().replace("{value}", &format!("{:.0}", at.get() * 100.0));
    let lit = move || if ink() { color::inverse_accent() } else { color::signal() };
    let track = canvas(move || {
        let (w, rad) = (wide(), |deg: f32| (deg - 90.0) * PI / 180.0);
        Painter::new()
            .stroke_color(nsh_core::prelude::color(if ink() { color::inverse_line() } else { color::border() }))
            .line_width(stroke::HAIRLINE.0)
            .begin_path()
            .arc(w / 2.0, w / 2.0, w / 2.0 - space::S4.0, rad(-ARC), rad(ARC))
            .stroke()
    })
    .absolute()
    .inset(space::S0);
    let ring = move || {
        let (w, m) = (wide(), mode.get());
        let r = w / 2.0 - space::S1.0 - space::S2.0 / 2.0;
        view()
            .absolute()
            .inset(space::S0)
            .children((0..LEDS).map(move |i| {
                let deg = -ARC + 2.0 * ARC * i as f32 / (LEDS - 1) as f32;
                let a = (deg - 90.0) * PI / 180.0;
                let (stops, glow) = lights(m, i);
                view()
                    .absolute()
                    .left(px(w / 2.0 + r * a.cos() - space::S2.0 / 2.0))
                    .top(px(w / 2.0 + r * a.sin() - space::S2.0 / 2.0))
                    .size(space::S2)
                    .rounded(radius::PILL)
                    .bg(color::led_off)
                    .child(view().absolute().inset(space::S0).rounded(radius::PILL).bg(lit).bind_opacity(&level.interpolate(&stops, &glow)))
            }))
            .into_element()
    };
    state_transition(view())
        .role(AccessibilityRole::Adjustable)
        .focusable(true)
        .label(move || SharedString::from(format!("{} {} {}", props.label.get(), name(), readout())))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press(move || {
            let to = (mode.get_untracked() + 1) % 3;
            mode.set(to);
            cx.emit(LedRingEvent::Mode(to));
        })
        .relative()
        .self_start()
        .items_center()
        .justify_center()
        .min_w(touch_height(px(0.0)))
        .w(move || px(wide()))
        .h(move || px(wide()))
        .rounded(radius::PILL)
        .bg(move || if ink() { color::inverse() } else { color::card() })
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .focus_visible(|s| s.border_color(color::ring))
        .child(track)
        .child(dynamic(ring))
        .child(typeset(text(readout), text::LABEL).text_color(move || if ink() { color::inverse_foreground() } else { color::foreground() }))
        .child(typeset(text(name), text::MICRO).text_color(move || if ink() { color::inverse_accent() } else { color::muted_foreground() }))
}
