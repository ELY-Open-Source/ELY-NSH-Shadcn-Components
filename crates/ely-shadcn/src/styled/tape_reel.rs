//! 0352 TapeReel: two reels in plan view; tape packs move from the supply to the take-up reel on the render thread while the reels spin at the angular speed their pack radius gives, stop coasts them to rest, and winding runs both fast in either direction (reference image 4 transport keys and tape counters, image 5 graticule).

use std::{f32::consts::PI, time::Duration};

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    motion::{animate, state_transition},
    styled::{
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        scrubber::clock,
        segmented_control::{SegmentedControlVariant, segmented_control},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`TapeReel`]; `paper` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TapeReelVariant {
    /// Ink reels on bone.
    #[default]
    Paper,
    /// Bone reels on ink.
    Ink,
}

/// The props of [`TapeReel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TapeReelProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The position in seconds.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The tape's length in seconds.
    #[prop(default = 1800.0)]
    pub duration: Prop<f32>,
    /// The tape speed names, slow first; the second runs twice as fast.
    #[prop(default)]
    pub speeds: Prop<Vec<SharedString>>,
    /// The play, stop, rewind and fast forward key names, and the readout with `{time}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TapeReelVariant>,
    /// The reel diameter: 96, 128 or 160 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`TapeReel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TapeReelEvent {
    /// The transport changed: 0 stop, 1 play, 2 rewind, 3 fast forward; with the position in seconds.
    #[args(mode, seconds)]
    Transport(u32, f32),
    /// Another tape speed was chosen.
    #[args(index)]
    Speed(u32),
}

/// Transport modes.
const STOP: u32 = 0;
const PLAY: u32 = 1;
const REWIND: u32 = 2;
const FORWARD: u32 = 3;
/// How many times play speed winding runs.
const WIND: f32 = 24.0;
/// The empty hub as a share of the full reel radius.
const HUB: f32 = 0.34;
/// Pack keyframes per run.
const SAMPLES: usize = 8;
/// Degrees a stopping reel coasts.
const COAST: f32 = 40.0;
/// Degrees per second of a full reel at play speed.
const SPIN: f32 = 90.0;

/// Pack radius share of a reel holding `share` of the tape.
fn pack(share: f32) -> f32 {
    (HUB * HUB + (1.0 - HUB * HUB) * share.clamp(0.0, 1.0)).sqrt()
}

/// A tape deck, its reels narrowing to the width given: the keys run the transport; with the deck focused, space plays or stops and the arrows wind.
#[component]
pub fn TapeReel(props: TapeReelProps, cx: Scope<TapeReelEvent>) -> impl IntoElement {
    let full = move || match props.size.get() {
        Size::Small => space::S9.0 + space::S6.0,
        Size::Default => space::S9.0 * 2.0,
        Size::Large => space::S9.0 * 2.0 + space::S6.0,
    };
    let fit = signal(None::<f32>);
    let reel = move || fit.get().unwrap_or_else(full);
    let ink = move || props.variant.get() == TapeReelVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let length = move || props.duration.get().max(1.0);
    let (at, mode, speed, since, shown) = (signal(0.0f32), signal(STOP), signal(0u32), signal(nsh_core::time::now()), signal(0.0f32));
    effect(move || at.set(props.value.get().clamp(0.0, length())));
    let rate = move |m: u32| {
        let play = if speed.get_untracked() == 0 { 1.0 } else { 2.0 };
        match m {
            PLAY => play,
            FORWARD => WIND,
            REWIND => -WIND,
            _ => 0.0,
        }
    };
    let now_at = move || (at.get_untracked() + rate(mode.get_untracked()) * (nsh_core::time::now() - since.get_untracked()).as_secs_f32()).clamp(0.0, length());
    let (supply, take, left_turn, right_turn, head) = (animated_value(1.0), animated_value(HUB), animated_value(0.0), animated_value(0.0), animated_value(0.0));
    let spins = signal((0.0f32, 0.0f32, 0.0f32, 0.0f32));
    let turn = move |value: &AnimatedValue, from: f32, per_sec: f32| {
        if per_sec == 0.0 {
            return;
        }
        value.keyframes([Keyframe::new(from), Keyframe::new(from + 360.0 * per_sec.signum())], KeyframeTiming::new(360.0 / per_sec.abs() * 1000.0).easing(motion::LINEAR).infinite());
    };
    let go = move |m: u32| {
        let was = mode.get_untracked();
        if was == m {
            return;
        }
        let pos = now_at();
        if was != STOP && !reduce_motion() {
            let (l0, r0, wl, wr) = spins.get_untracked();
            let ran = (nsh_core::time::now() - since.get_untracked()).as_secs_f32();
            let (l, r) = ((l0 + wl * ran) % 360.0, (r0 + wr * ran) % 360.0);
            let coast = COAST * wl.signum();
            left_turn.set(l);
            right_turn.set(r);
            animate(&left_turn, l + coast, motion::EMPHASIS, motion::OUT);
            animate(&right_turn, r + coast, motion::EMPHASIS, motion::OUT);
            spins.set((l + coast, r + coast, 0.0, 0.0));
        }
        at.set(pos);
        mode.set(m);
        cx.emit(TapeReelEvent::Transport(m, pos));
    };
    effect(move || {
        let (m, from, d) = (mode.get(), at.get(), length());
        shown.set(from);
        let share = from / d;
        let v = rate(m);
        if m == STOP || v == 0.0 {
            animate(&supply, pack(1.0 - share), motion::FAST, motion::OUT);
            animate(&take, pack(share), motion::FAST, motion::OUT);
            animate(&head, 0.0, motion::BASE, motion::OUT);
            return;
        }
        since.set(nsh_core::time::now());
        let end = if v > 0.0 { d } else { 0.0 };
        let secs = ((end - from) / v).max(0.0);
        animate(&head, if m == PLAY { 1.0 } else { 0.0 }, motion::BASE, motion::OUT);
        if !reduce_motion() && secs > 0.0 {
            let timing = KeyframeTiming::new(secs * 1000.0).easing(motion::LINEAR);
            let s_at = |k: usize| (from + (end - from) * k as f32 / SAMPLES as f32) / d;
            supply.keyframes((0..=SAMPLES).map(|k| Keyframe::at(k as f32 / SAMPLES as f32, pack(1.0 - s_at(k)))), timing.clone());
            take.keyframes((0..=SAMPLES).map(|k| Keyframe::at(k as f32 / SAMPLES as f32, pack(s_at(k)))), timing);
            let (l0, r0, _, _) = spins.get_untracked();
            let (wl, wr) = (v * SPIN / pack(1.0 - share), v * SPIN / pack(share));
            turn(&left_turn, l0, wl);
            turn(&right_turn, r0, wr);
            spins.set((l0, r0, wl, wr));
        }
        let finish = set_timeout(Duration::from_secs_f32(secs), move || go(STOP));
        let tick = set_interval(Duration::from_millis(motion::TICK as u64), move || shown.set(now_at()));
        cleanup(move || {
            finish.cancel();
            tick.cancel();
        });
    });
    let line = move || if ink() { color::inverse_foreground() } else { color::foreground() };
    let wheel = move |turn: AnimatedValue, packed: AnimatedValue| {
        let spokes = canvas(move || {
            let d = reel();
            let (c, r) = (d / 2.0, d / 2.0);
            let mut p = Painter::new().stroke_color(nsh_core::prelude::color(line())).line_width(stroke::BORDER.0).begin_path().arc(c, c, r - stroke::BORDER.0, 0.0, 2.0 * PI).stroke().line_width(stroke::HAIRLINE.0);
            for k in 0..3 {
                let a = k as f32 * 2.0 * PI / 3.0;
                let (x0, y0, x1, y1) = (c + r * 0.12 * a.cos(), c + r * 0.12 * a.sin(), c + r * HUB * a.cos(), c + r * HUB * a.sin());
                p = p.begin_path().move_to(x0, y0).line_to(x1, y1).stroke();
                let w = a + PI / 3.0;
                p = p.begin_path().arc(c, c, r * 0.72, w - 0.35, w + 0.35).stroke();
            }
            p.begin_path().arc(c, c, r * 0.12, 0.0, 2.0 * PI).stroke()
        })
        .absolute()
        .inset(space::S0)
        .origin_center()
        .bind_transform(TransformKind::Rotate, &turn);
        view()
            .relative()
            .w(move || px(full()))
            .h(move || px(reel()))
            .flex_shrink(1.0)
            .min_w(space::S0)
            .on_layout(move |b: &Bounds<Points>| fit.set(Some(b.size.width.0)))
            .child(view().absolute().inset(space::S0).rounded(radius::PILL).bg(color::hatch).origin_center().bind_transform(TransformKind::Scale, &packed))
            .child(spokes)
    };
    let path = canvas(move || {
        let d = reel();
        let (w, h) = (d * 2.0 + space::S6.0, space::S6.0);
        let tone = if ink() { color::inverse_line() } else { color::border() };
        let mid = w / 2.0;
        Painter::new()
            .stroke_color(nsh_core::prelude::color(tone))
            .line_width(stroke::HAIRLINE.0)
            .begin_path()
            .move_to(d / 2.0, 0.0)
            .line_to(space::S4.0, h - space::S2.0)
            .line_to(w - space::S4.0, h - space::S2.0)
            .line_to(w - d / 2.0, 0.0)
            .stroke()
            .stroke_color(nsh_core::prelude::color(line()))
            .begin_path()
            .arc(space::S4.0, h - space::S3.0, space::S1.0, 0.0, 2.0 * PI)
            .arc(w - space::S4.0, h - space::S3.0, space::S1.0, 0.0, 2.0 * PI)
            .stroke()
            .stroke_rect(bounds(point(px(mid - space::S3.0), px(h - space::S3.0)), size(px(space::S6.0), px(space::S3.0))))
    })
    .w(move || px(reel() * 2.0 + space::S6.0))
    .h(space::S6);
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("space", keys.clone(), move |_| go(if mode.get_untracked() == STOP { PLAY } else { STOP }));
        on_key_with("left", keys.clone(), move |_| go(REWIND));
        on_key_with("right", keys.clone(), move |_| go(FORWARD));
    });
    let key = move |glyph: IconGlyph, name: usize, m: u32| {
        icon_button()
            .glyph(glyph)
            .label(Prop::bind(move || word(name)))
            .variant(Prop::bind(move || if mode.get() == m && m != STOP { IconButtonVariant::Accent } else { IconButtonVariant::Outline }))
            .on_press(move || go(m))
    };
    let deck = state_transition(view())
        .role(AccessibilityRole::Group)
        .focusable(true)
        .label(props.label)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .self_start()
        .max_w(relative(1.0))
        .items_center()
        .p(space::S3)
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if ink() { color::inverse() } else { color::card() })
        .focus_visible(|s| s.border_color(color::ring))
        .child(view().flex_row().gap(space::S6).child(wheel(left_turn, supply)).child(wheel(right_turn, take)))
        .child(path)
        .child(view().absolute().bottom(space::S3).size(space::S2).rounded(radius::PILL).bg(color::destructive).bind_opacity(&head));
    view()
        .self_start()
        .max_w(relative(1.0))
        .gap(space::S3)
        .child(deck)
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(space::S3)
                .child(typeset(text(move || word(4).replace("{time}", &clock(shown.get() as f64))), text::READOUT).text_color(color::foreground))
                .child(
                    segmented_control()
                        .label(props.label)
                        .items(props.speeds)
                        .value(Prop::bind(move || speed.get()))
                        .variant(SegmentedControlVariant::Solid)
                        .size(Size::Small)
                        .on_change(move |i: &u32| {
                            let pos = now_at();
                            speed.set(*i);
                            at.set(pos);
                            cx.emit(TapeReelEvent::Speed(*i));
                        }),
                ),
        )
        .child(view().flex_row().gap(space::S2).child(key(IconGlyph::Previous, 2, REWIND)).child(key(IconGlyph::Play, 0, PLAY)).child(key(IconGlyph::Stop, 1, STOP)).child(key(IconGlyph::Next, 3, FORWARD)))
}
