//! 0321 PeakMeter: one dBFS column per channel; the column rises fast and falls slow, a peak tick holds and then drops, and the clip lamp latches until reset (reference image 1 zone colors, image 5 graticule ticks).

use std::time::Duration;

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`PeakMeter`]; `zones` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PeakMeterVariant {
    /// Signal, accent and vermilion zones.
    #[default]
    Zones,
    /// One ink column, vermilion only over -6 dBFS.
    Mono,
}

/// The props of [`PeakMeter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PeakMeterProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// Each channel's name, under its column.
    #[prop(default)]
    pub channels: Prop<Vec<SharedString>>,
    /// Each channel's level in dBFS, -60 to 0.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// The hold caption, the clip lamp, what screen readers call the reset key, and the readout with `{value}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PeakMeterVariant>,
    /// The column height: 96, 160 or 240 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`PeakMeter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PeakMeterEvent {
    /// The holds and the clip lamp were cleared.
    Reset,
}

/// The floor of the scale in dBFS.
const FLOOR: f32 = -60.0;
/// Where the accent and vermilion zones start in dBFS.
const ZONES: [f32; 2] = [-18.0, -6.0];

fn share(db: f32) -> f32 {
    (db.clamp(FLOOR, 0.0) - FLOOR) / -FLOOR
}

/// A peak meter; screen readers hear the label and the held peak.
#[component]
pub fn PeakMeter(props: PeakMeterProps, cx: Scope<PeakMeterEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S9.0 * 1.5,
        Size::Default => space::S9.0 * 2.5,
        Size::Large => space::S9.0 * 3.75,
    };
    let mono = move || props.variant.get() == PeakMeterVariant::Mono;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let level = move |i: usize| props.values.with(|v| v.get(i).copied().unwrap_or(FLOOR));
    let (clip, round) = (signal(false), signal(0u32));
    effect(move || {
        if props.values.with(|v| v.iter().any(|&db| db >= 0.0)) {
            clip.set(true);
        }
    });
    let peaks = signal(Vec::<f32>::new());
    let top = move || peaks.with(|p| p.iter().copied().fold(FLOOR, f32::max));
    let reset = move || {
        clip.set(false);
        peaks.set(Vec::new());
        round.update(|r| *r += 1);
        cx.emit(PeakMeterEvent::Reset);
    };
    let column = move |i: usize| {
        let (fill, tick, held, stamp, now) = (animated_value(share(level(i))), animated_value(share(level(i))), signal(FLOOR), signal(0u32), signal(share(level(i))));
        effect(move || {
            let db = level(i);
            let rising = share(db) > now.get_untracked();
            now.set(share(db));
            animate(&fill, share(db), if rising { motion::FAST } else { motion::EMPHASIS }, motion::OUT);
            if db <= held.get_untracked() {
                return;
            }
            held.set(db);
            peaks.update(|p| {
                p.resize(p.len().max(i + 1), FLOOR);
                p[i] = db;
            });
            tick.set(share(db));
            stamp.update(|s| *s += 1);
            let mine = stamp.get_untracked();
            set_timeout(Duration::from_millis(motion::HOLD as u64), move || {
                if stamp.get_untracked() == mine {
                    held.set(FLOOR);
                    animate(&tick, now.get_untracked(), motion::EMPHASIS, motion::IN);
                }
            });
        });
        effect(move || {
            if round.get() > 0 {
                held.set(FLOOR);
                stamp.update(|s| *s += 1);
                animate(&tick, now.get_untracked(), motion::FAST, motion::OUT);
            }
        });
        let zones = canvas(move || {
            let h = tall();
            let mut p = Painter::new();
            let bands = [(FLOOR, ZONES[0], color::signal()), (ZONES[0], ZONES[1], if mono() { color::foreground() } else { color::accent() }), (ZONES[1], 0.0, color::destructive())];
            for (from, to, ink) in bands {
                let ink = if mono() && from < ZONES[1] { color::foreground() } else { ink };
                p = p.fill_color(nsh_core::prelude::color(ink)).fill_rect(0.0, h * (1.0 - share(to)), space::S3.0, h * (share(to) - share(from)));
            }
            for db in (FLOOR as i32..=0).step_by(6) {
                p = p.fill_color(nsh_core::prelude::color(color::card())).fill_rect(0.0, h * (1.0 - share(db as f32)), space::S3.0, stroke::HAIRLINE.0);
            }
            p
        })
        .absolute()
        .inset(space::S0);
        view()
            .items_center()
            .gap(space::S1)
            .child(
                view()
                    .relative()
                    .w(space::S3)
                    .h(move || px(tall()))
                    .overflow_hidden()
                    .border(stroke::HAIRLINE)
                    .border_color(color::foreground)
                    .child(zones)
                    .child(view().absolute().inset(space::S0).bg(color::led_off).bind_transform(TransformKind::TranslateY, &fill.interpolate(&[0.0, 1.0], &[0.0, -tall()])))
                    .child(view().absolute().left(space::S0).right(space::S0).top(space::S0).h(stroke::BORDER).bg(color::foreground).bind_transform(TransformKind::TranslateY, &tick.interpolate(&[0.0, 1.0], &[tall() - stroke::BORDER.0, 0.0]))),
            )
            .child(typeset(text(move || props.channels.with(|c| c.get(i).cloned().unwrap_or_default())), text::MICRO).uppercase().text_color(color::muted_foreground))
    };
    let scale = move || {
        let h = tall();
        view().relative().w(space::S6).h(px(h)).children((FLOOR as i32..=0).step_by(12).map(move |db| {
            typeset(text(db.to_string()), text::MICRO).absolute().right(space::S0).top(px(h * (1.0 - share(db as f32)) - space::S2.0)).text_color(color::muted_foreground)
        }))
        .into_element()
    };
    let readout = move || word(3).replace("{value}", &format!("{:.1}", top()));
    let key = state_transition(nsh_base::button())
        .accessibility_label(move || Some(word(2)))
        .on_press(reset)
        .flex_row()
        .items_center()
        .gap(space::S1)
        .px(space::S2)
        .h(touch_height(size::CONTROL_SMALL))
        .rounded(radius::KEY)
        .border(stroke::HAIRLINE)
        .border_color(color::foreground)
        .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
        .child(view().size(space::S2).rounded(radius::PILL).bg(move || if clip.get() { color::destructive() } else { color::led_off() }))
        .child(typeset(text(move || word(1)), text::MICRO).text_color(move || if clip.get() { color::destructive() } else { color::muted_foreground() }));
    view()
        .gap(space::S2)
        .self_start()
        .child(
            view()
                .accessible(true)
                .role(AccessibilityRole::Image)
                .label(move || SharedString::from(format!("{} {}", props.label.get(), readout())))
                .flex_row()
                .items_start()
                .gap(space::S2)
                .child(dynamic(scale))
                .child(dynamic(move || view().flex_row().gap(space::S2).children((0..props.values.with(Vec::len).max(props.channels.with(Vec::len))).map(column)).into_element())),
        )
        .child(typeset(text(move || word(0)), text::MICRO).text_color(color::muted_foreground))
        .child(typeset(text(readout), text::LABEL).text_color(color::foreground))
        .child(key)
}
