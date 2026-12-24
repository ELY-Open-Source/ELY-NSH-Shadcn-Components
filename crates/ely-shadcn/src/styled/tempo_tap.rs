//! 0336 TempoTap: a pad to tap in time, a ring running out of it with each tap, the tempo of the taps under it.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::{animate, state_transition},
    styled::{
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        look::{named, raised, ringed, says},
        metronome::tempo,
        text::{fill, typeset},
    },
    tokens::{color, motion, opacity, radius, shadow, space, stroke, text},
};

/// The look of a [`TempoTap`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TempoTapVariant {
    /// A pad with a border.
    #[default]
    Outline,
    /// A pad filled in the primary color.
    Primary,
}

/// The props of [`TempoTap`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TempoTapProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The tempo in beats per minute; 0 shows the hint.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The word on the pad, the readout with `{value}`, the hint and the reset button's name.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TempoTapVariant>,
    /// The side of the pad: 128, 160 or 224 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`TempoTap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TempoTapEvent {
    /// Taps set a new tempo.
    #[args(bpm)]
    Change(f32),
    /// The reset button cleared the tempo.
    Reset,
}

/// Taps averaged into a tempo.
const TAPS: usize = 4;

/// A gap longer than this in seconds starts a new run.
const GAP: f32 = 2.0;

/// Rings on their way at once.
const RINGS: usize = 3;

/// The side of a ring as a share of the pad's, and how much of that it starts and ends at.
const RING: f32 = 0.5;
const REACH: [f32; 2] = [0.4, 2.8];

/// How far a tap presses the pad in.
const PRESSED: f32 = 0.98;

/// A touch, Enter or Space taps; once there is a tempo, the edge of the pad pulses with it.
#[component]
pub fn TempoTap(props: TempoTapProps, cx: Scope<TempoTapEvent>) -> impl IntoElement {
    let side = move || match props.size.get() {
        Size::Small => space::S16 * 2.0,
        Size::Default => space::S16 * 2.5,
        Size::Large => space::S16 * 3.5,
    };
    let filled = move || props.variant.get() == TempoTapVariant::Primary;
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let given = move || Some(props.value.get()).filter(|&v| v > 0.0).map_or(0.0, tempo);
    let bpm = signal(untracked(given));
    effect(move || bpm.set(given()));
    let (taps, next) = (signal(Vec::<nsh_core::time::Instant>::new()), signal(0usize));
    let rings: [AnimatedValue; RINGS] = std::array::from_fn(|_| animated_value(1.0));
    let squash = animated_value(0.0);
    let tap = move || {
        let at = nsh_core::time::now();
        taps.update(|t| {
            if t.last().is_some_and(|&last| at.duration_since(last).as_secs_f32() > GAP) {
                t.clear();
            }
            t.push(at);
            if t.len() > TAPS + 1 {
                t.remove(0);
            }
        });
        if !reduce_motion() {
            let k = next.get_untracked();
            rings[k].keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::EMPHASIS).easing(motion::OUT));
            next.set((k + 1) % RINGS);
            squash.set(1.0);
            animate(&squash, 0.0, motion::BASE, motion::OUT);
        }
        let span = taps.with(|t| (t.len() > 1).then(|| (t[t.len() - 1].duration_since(t[0]).as_secs_f32(), t.len() - 1)));
        if let Some((secs, beats)) = span {
            let to = tempo(60.0 * beats as f32 / secs);
            log::info!(target: "ely::tempo_tap", "tap tempo {to:.1} from {beats} beats");
            bpm.set(to);
            cx.emit(TempoTapEvent::Change(to));
        }
    };
    let pulse = animated_value(0.0);
    effect(move || {
        let rate = bpm.get();
        if rate <= 0.0 || reduce_motion() {
            pulse.stop();
            pulse.set(0.0);
            return;
        }
        pulse.keyframes([Keyframe::new(1.0), Keyframe::at(0.3, 0.0), Keyframe::new(0.0)], KeyframeTiming::new(60000.0 / rate).easing(motion::LINEAR).infinite());
    });
    let set = move || bpm.get() > 0.0;
    let shown = move || if set() { fill(&word(1), &[("value", &format!("{:.1}", bpm.get()))]) } else { word(2) };
    let tone = move || if filled() { color::primary_foreground() } else { color::primary() };
    let count = move |i: usize| view().size(space::S1_5).rounded(radius::FULL).bg(move || tone().opacity(if taps.with(Vec::len) > i { 1.0 } else { opacity::REST }));
    let pad = state_transition(view())
        .role(AccessibilityRole::Button)
        .focusable(true)
        .label(move || SharedString::from(format!("{} {}", props.label.get(), shown()).trim_end().to_string()))
        .on_press_down(move |_: &PressEvent| tap())
        .on_press(move |e: &PressEvent| {
            if e.clicks == 0 {
                tap();
            }
        })
        .relative()
        .items_center()
        .justify_center()
        .gap(space::S2)
        .size(side)
        .overflow_hidden()
        .rounded(radius::XL)
        .border(stroke::BORDER)
        .border_color(move || if filled() { color::primary() } else { color::input() })
        .bg(move || if filled() { color::primary() } else { raised() })
        .shadow(shadow::XS)
        .cursor(Cursor::Pointer)
        .hover(move |s| s.bg(move || if filled() { color::primary().opacity(opacity::HOVER) } else { color::accent() }))
        .focus_visible(ringed)
        .bind_transform(TransformKind::Scale, &squash.interpolate(&[0.0, 1.0], &[1.0, PRESSED]))
        .children(rings.map(|ring| {
            view()
                .absolute()
                .size(move || side() * RING)
                .rounded(radius::FULL)
                .border(stroke::BORDER)
                .border_color(tone)
                .bind_opacity(&ring.interpolate(&[0.0, 1.0], &[opacity::DISABLED, 0.0]))
                .bind_transform(TransformKind::Scale, &ring.interpolate(&[0.0, 1.0], &REACH))
        }))
        .child(view().absolute().inset(space::S0).rounded(radius::XL).border(stroke::LINE).border_color(tone).bind_opacity(&pulse))
        .child(named(move || word(0), move || typeset(text(move || word(0)), text::H3).text_color(tone)))
        .child(view().flex_row().gap(space::S1_5).children((0..TAPS).map(count)));
    let reset = move || icon_button()
        .glyph(IconGlyph::TurnBack)
        .label(move || word(3))
        .variant(IconButtonVariant::Ghost)
        .size(Size::Small)
        .disabled(move || !set() && taps.with(Vec::is_empty))
        .on_press(move || {
            taps.set(Vec::new());
            bpm.set(0.0);
            cx.emit(TempoTapEvent::Reset);
        });
    let readout = move || typeset(text(shown), text::BODY)
        .tabular_nums()
        .text_color(move || if set() { color::foreground() } else { color::muted_foreground() })
        .style_when(set, |s| s.font_weight(FontWeight(text::LABEL.weight)));
    view().self_start().gap(space::S2).child(pad).child(view().w(side).flex_row().items_center().gap(space::S2).style_when(move || shown().is_empty() && word(3).is_empty(), |s| s.hidden()).child(view().flex_1().child(named(shown, readout))).child(named(move || word(3), reset)))
}
