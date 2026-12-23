//! 0336 TempoTap: a large tap pad; each tap sends a ring out from the pad, four lamps count the run, and once a tempo is set the pad's edge pulses on the beat (reference image 3 pads, image 2 lamps).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`TempoTap`]; `rubber` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TempoTapVariant {
    /// A bone pad with ink rings.
    #[default]
    Rubber,
    /// An ink pad with accent rings.
    Ink,
}

/// The props of [`TempoTap`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TempoTapProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The tempo in beats per minute; 0 shows the hint.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The pad legend, the readout with `{value}`, the hint and the reset key's name.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TempoTapVariant>,
    /// The pad side: 128, 160 or 224 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`TempoTap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TempoTapEvent {
    /// Taps set a new tempo.
    #[args(bpm)]
    Change(f32),
    /// The reset key cleared the tempo.
    Reset,
}

/// Taps averaged into a tempo.
const TAPS: usize = 4;
/// A gap longer than this in seconds starts a new run.
const GAP: f32 = 2.0;
/// Rings in flight at once.
const RINGS: usize = 3;

/// A tap tempo pad: touch-down, Enter or Space taps; the reset key clears.
#[component]
pub fn TempoTap(props: TempoTapProps, cx: Scope<TempoTapEvent>) -> impl IntoElement {
    let side = move || match props.size.get() {
        Size::Small => space::S9.0 * 2.0,
        Size::Default => space::S9.0 * 2.5,
        Size::Large => space::S9.0 * 3.5,
    };
    let ink = move || props.variant.get() == TempoTapVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let bpm = signal(props.value.get_untracked());
    effect(move || bpm.set(props.value.get()));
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
            let to = (60.0 * beats as f32 / secs).clamp(20.0, 300.0);
            log::info!(target: "ely::tempo_tap", "tap tempo {to:.1} from {beats} beats");
            bpm.set(to);
            cx.emit(TempoTapEvent::Change(to));
        }
    };
    let pulse = animated_value(0.0);
    effect(move || {
        let tempo = bpm.get();
        if tempo <= 0.0 || reduce_motion() {
            pulse.stop();
            pulse.set(0.0);
            return;
        }
        pulse.keyframes([Keyframe::new(1.0), Keyframe::at(0.3, 0.0), Keyframe::new(0.0)], KeyframeTiming::new(60000.0 / tempo).easing(motion::LINEAR).infinite());
    });
    let shown = move || if bpm.get() > 0.0 { SharedString::from(word(1).replace("{value}", &format!("{:.1}", bpm.get()))) } else { word(2) };
    let line = move || if ink() { color::inverse_accent() } else { color::foreground() };
    let grain = canvas(move || {
        let (s, dot) = (side(), if ink() { color::inverse_line() } else { color::border() });
        let mut p = Painter::new().fill_color(nsh_core::prelude::color(dot));
        let n = (s / space::S3.0) as u32;
        for row in 1..n {
            for col in 1..n {
                p = p.fill_rect(col as f32 * space::S3.0, row as f32 * space::S3.0, stroke::HAIRLINE.0, stroke::HAIRLINE.0);
            }
        }
        p
    })
    .absolute()
    .inset(space::S0);
    let pad = state_transition(view())
        .role(AccessibilityRole::Button)
        .focusable(true)
        .label(move || SharedString::from(format!("{} {}", props.label.get(), shown())))
        .on_press_down(move |_: &PressEvent| tap())
        .on_press(move |e: &PressEvent| {
            if e.clicks == 0 {
                tap();
            }
        })
        .relative()
        .items_center()
        .justify_center()
        .size(move || touch_height(px(side())))
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if ink() { color::inverse() } else { color::card() })
        .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
        .bind_transform(TransformKind::Scale, &squash.interpolate(&[0.0, 1.0], &[1.0, 0.97]))
        .child(grain)
        .children(rings.map(|ring| {
            view()
                .absolute()
                .size(move || px(side() * 0.5))
                .rounded(radius::PILL)
                .border(stroke::BORDER)
                .border_color(line)
                .bind_opacity(&ring.interpolate(&[0.0, 1.0], &[1.0, 0.0]))
                .bind_transform(TransformKind::Scale, &ring.interpolate(&[0.0, 1.0], &[0.4, 1.9]))
        }))
        .child(view().absolute().inset(space::S0).rounded(radius::MICRO).border(stroke::FOCUS).border_color(color::accent).bind_opacity(&pulse))
        .child(typeset(text(move || word(0)), text::LEAD).text_color(line));
    let reset = state_transition(nsh_base::button())
        .accessibility_label(move || Some(word(3)))
        .on_press(move || {
            taps.set(Vec::new());
            bpm.set(0.0);
            cx.emit(TempoTapEvent::Reset);
        })
        .items_center()
        .justify_center()
        .size(touch_height(size::CONTROL_SMALL))
        .rounded(radius::KEY)
        .border(stroke::HAIRLINE)
        .border_color(color::foreground)
        .text_color(color::foreground)
        .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
        .child(icon().glyph(IconGlyph::Undo).size(Size::Small));
    view()
        .self_start()
        .gap(space::S2)
        .child(pad)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(view().flex_row().gap(space::S1).children((0..TAPS).map(move |i| view().size(space::S2).rounded(radius::PILL).bg(move || if taps.with(Vec::len) > i { color::signal() } else { color::led_off() }))))
                .child(typeset(text(shown), text::LABEL).flex_1().text_color(move || if bpm.get() > 0.0 { color::foreground() } else { color::muted_foreground() }))
                .child(reset),
        )
}
