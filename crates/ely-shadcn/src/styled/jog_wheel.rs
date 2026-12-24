//! 0308 JogWheel: a platter that moves a playhead, one frame a notch when jogged and ten when scrubbed, its counter running along.

use nsh_core::{BoxShadow, TransformKind, element::{Spring, linked_signal}, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_min,
    motion::{spring, state_transition},
    styled::{
        crossfader::{choice, mode},
        knob::{paint, spot},
        look::{ringed, says},
        text::typeset,
    },
    tokens::{color, motion, opacity, radius, shadow, space, stroke, text},
};

/// The look of a [`JogWheel`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum JogWheelVariant {
    /// A platter in the card color.
    #[default]
    Default,
    /// A platter in the primary color.
    Filled,
}

/// The props of [`JogWheel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct JogWheelProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The modes' names: jog, then scrub; empty shows no choice.
    #[prop(default)]
    pub modes: Prop<Vec<SharedString>>,
    /// The counter under the platter: `{value}` is the frame; empty shows none.
    #[prop(default)]
    pub readout: Prop<SharedString>,
    /// The frame; the wheel keeps what was turned to until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The mode: 0 jog, a frame a notch and coasting on after a flick; 1 scrub, ten frames a notch.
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
    /// The platter was let go or a key turned it: the frame it comes to rest on.
    #[args(frame)]
    Change(u32),
    /// Another mode was chosen: its index.
    #[args(index)]
    Mode(u32),
}

/// The modes there are.
const MODES: usize = 2;

/// The turn of the rim from one notch to the next.
const NOTCH: f32 = space::S2.0;

/// The frames of a notch while scrubbing.
const SCRUB: i64 = 10;

/// The marks around the rim.
const MARKS: usize = 48;

/// How far a flick carries the platter on, in seconds at the speed it was let go.
const COAST: f32 = motion::SLOW / motion::TICK / 2.0;

/// How near to its rest a coasting platter has arrived, in points.
const ARRIVED: f32 = 0.5;

/// The room between the marks and the plate inside them.
const PLATE: f32 = space::S4.0;

/// The side of the hollow for a finger and its distance from the plate's edge, as shares of the platter's side.
const HOLLOW: (f32, f32) = (0.22, 0.06);

/// The shade that sinks the hollow into the platter.
const SUNK: [BoxShadow; 1] = [BoxShadow { inset: true, ..shadow::XS[0] }];

/// The side of the platter at `size`.
fn platter(size: Size) -> Points {
    match size {
        Size::Small => space::S16 * 2.0,
        Size::Default => space::S16 * 3.0,
        Size::Large => space::S16 * 4.0,
    }
}

/// A sideways drag turns the platter and its rim follows the finger; the arrow keys turn it by a notch, with Shift by ten.
#[component]
pub fn JogWheel(props: JogWheelProps, cx: Scope<JogWheelEvent>) -> impl IntoElement {
    let travel = animated_value(0.0);
    // Where the platter rests and the frame there, which may lie before the first one while it coasts.
    let (rest, count) = (stored(0.0_f32), stored(0_i64));
    let (touching, live) = (stored(false), signal(None::<f32>));
    let frame = linked_signal(move || props.value.get());
    let names = move || props.modes.with(|m| m.iter().take(MODES).cloned().collect::<Vec<_>>());
    let mode = mode(props.mode, names, MODES);
    let notches = move |to: f32| ((to - rest.get()) / NOTCH).round() as i64;
    let held = |frame: i64| frame.clamp(0, u32::MAX.into()) as u32;
    let gain = move || if mode.get() == 1 { SCRUB } else { 1 };
    let shown = move || live.get().map_or_else(|| frame.get(), |to| held(count.get() + notches(to) * gain()));
    // Follows the platter until it is let go and has come to rest.
    fn run(travel: AnimatedValue, rest: Stored<f32>, touching: Stored<bool>, live: Signal<Option<f32>>) {
        request_animation_frame(move |_| {
            spawn(async move {
                let at = travel.value().await;
                if touching.get() || (at - rest.get()).abs() > ARRIVED {
                    live.set(Some(at));
                    run(travel, rest, touching, live);
                } else {
                    live.set(None);
                }
            });
        });
    }
    let land = move |by: i64, physics: Spring| {
        rest.replace(rest.get() + by as f32 * NOTCH);
        count.replace(count.get() + by * gain());
        spring(&travel, rest.get(), physics);
        let next = held(count.get());
        if next != frame.get() {
            frame.set(next);
            cx.emit(JogWheelEvent::Change(next));
        }
    };
    let nudge = move |by: i64| {
        live.set(None);
        count.replace(frame.get().into());
        land(by, motion::SNAP);
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        for (key, by) in [("right", 1), ("left", -1), ("shift+right", 10), ("shift+left", -10)] {
            on_key_with(key, KeyOptions { when: When::NotEditing, repeat: true, ..KeyOptions::default() }, move |_| nudge(by));
        }
    });
    let filled = move || props.variant.get() == JogWheelVariant::Filled;
    let disc = dynamic(move || {
        let side = platter(props.size.get());
        let marks = canvas(move || {
            let (mid, rim) = (side.0 / 2.0, side.0 / 2.0 - space::S1_5.0);
            let tone = if filled() { color::primary_foreground().opacity(opacity::RING) } else { color::input() };
            let p = Painter::new().stroke_color(paint(tone)).line_width(stroke::BORDER.0).begin_path().arc(mid, mid, mid - PLATE, 0.0, std::f32::consts::TAU).stroke();
            (0..MARKS).fold(p, |p, i| {
                let at = i as f32 * 360.0 / MARKS as f32;
                let ((x, y), (to_x, to_y)) = (spot(mid, rim, at), spot(mid, rim - space::S1.0, at));
                p.begin_path().move_to(x, y).line_to(to_x, to_y).stroke()
            })
        });
        let hollow = view()
            .size(side * HOLLOW.0)
            .rounded(radius::FULL)
            .border(stroke::BORDER)
            .border_color(move || if filled() { AdaptiveColor::TRANSPARENT } else { color::border() })
            .bg(move || if filled() { color::primary_foreground().opacity(opacity::ERROR_RING) } else { color::muted() })
            .shadow(SUNK);
        view()
            .size(side)
            .items_center()
            .pt(px(PLATE) + side * HOLLOW.1)
            .bind_transform(TransformKind::Rotate, &travel.mul((2.0 / side.0).to_degrees()))
            .child(marks.absolute().inset(space::S0))
            .child(hollow)
    });
    let plate = view()
        .rounded(radius::FULL)
        .border(stroke::BORDER)
        .border_color(move || if filled() { color::primary() } else { color::border() })
        .bg(move || if filled() { color::primary() } else { color::card() })
        .shadow(shadow::MD)
        .group_hover(|s| s.shadow(shadow::LG))
        .group_focus_visible(ringed)
        .child(disc);
    let spoken = move |frame: u32| SharedString::from(props.readout.with(|r| r.replace("{value}", &frame.to_string())));
    let action = |name: &str| nsh_core::AccessibilityActionDef { name: name.into(), label: None };
    let wheel = view()
        .group()
        .min_w(touch_min())
        .rounded(radius::FULL)
        .cursor(Cursor::EwResize)
        .accessible(true)
        .role(AccessibilityRole::Adjustable)
        .label(props.label)
        .accessibility_value(move || Some(nsh_core::AccessibilityValue { min: Some(0.0), now: Some(frame.get() as f32), text: Some(spoken(frame.get()).to_string()).filter(|t| says(t)).map(Into::into), ..Default::default() }))
        .accessibility_actions(vec![action("increment"), action("decrement")])
        .on_accessibility_action(move |name: &str| match name {
            "increment" => nudge(1),
            "decrement" => nudge(-1),
            _ => {}
        })
        .focusable(true)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .pan_values(Some(&travel), None)
        .on_pan_start(move |_: &PanEvent| {
            touching.replace(true);
            count.replace(frame.get().into());
            let idle = live.with(Option::is_none);
            live.set(Some(rest.get()));
            if idle {
                run(travel, rest, touching, live);
            }
        })
        .on_pan_end(move |e: &PanEvent| {
            touching.replace(false);
            let ended = e.value_x.expect("a jog wheel's pan binds its travel");
            let coasts = mode.get() == 0 && !reduce_motion();
            let on = if coasts { e.velocity_x * COAST } else { 0.0 };
            land(notches(ended + on), Spring { velocity: Some(if coasts { e.velocity_x } else { 0.0 }), ..motion::GENTLE });
        })
        .child(state_transition(plate));
    let counter = dynamic(move || {
        props.readout.with(|r| says(r)).then(|| {
            let line = move || SharedString::from(props.readout.with(|r| r.replace("{value}", &format!("{:06}", shown()))));
            typeset(text(line).number_of_lines(1), text::H2).tabular_nums().text_color(color::foreground)
        })
    });
    let pick = move |i: usize| {
        mode.set(i as u32);
        cx.emit(JogWheelEvent::Mode(i as u32));
    };
    let modes = choice(move || props.label.get(), names, move || mode.get() as usize, pick);
    // Hugs the platter in a column without leaving the middle of a row.
    view().items_start().flex_shrink(1.0).min_h(auto()).child(view().max_w(relative(1.0)).items_center().gap(space::S3).child(wheel).child(counter).child(modes))
}
