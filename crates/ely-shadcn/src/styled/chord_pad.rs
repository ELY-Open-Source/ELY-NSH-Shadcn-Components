//! 0339 ChordPad: eight chord pads over a voicing strip; a struck pad flashes and its chord tones light on the strip, together or one after another when strum is on (reference image 3 pads, image 2 lamps).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`ChordPad`]; `rubber` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ChordPadVariant {
    /// Bone pads, accent light.
    #[default]
    Rubber,
    /// Ink pads, signal light.
    Ink,
}

/// The props of [`ChordPad`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChordPadProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The chord symbols, four to a row: a root such as `C` or `F#`, then nothing, `m`, `dim`, `7`, `m7` or `maj7`.
    #[prop(default)]
    pub chords: Prop<Vec<SharedString>>,
    /// The key name shown in the readout.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The key readout with `{key}` and the strum key legend.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ChordPadVariant>,
    /// The pad height: 48, 64 or 80 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`ChordPad`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChordPadEvent {
    /// A pad was struck.
    #[args(index)]
    Play(u32),
    /// Strum turned on or off.
    #[args(on)]
    Strum(bool),
}

/// Pads to a row.
const ROW: usize = 4;
/// White keys on the voicing strip, two octaves.
const WHITES: u32 = 14;

/// The semitones above C of the tones of `symbol`, root first.
fn tones(symbol: &str) -> Vec<u32> {
    let mut chars = symbol.chars();
    let root = match chars.next() {
        Some('C') => 0,
        Some('D') => 2,
        Some('E') => 4,
        Some('F') => 5,
        Some('G') => 7,
        Some('A') => 9,
        Some('B') => 11,
        other => {
            log::warn!(target: "ely::chord_pad", "no chord root in {symbol:?} ({other:?})");
            return Vec::new();
        }
    };
    let rest = chars.as_str();
    let (root, quality) = match rest.chars().next() {
        Some('#') => (root + 1, &rest[1..]),
        Some('b') => (root + 11, &rest[1..]),
        _ => (root, rest),
    };
    let shape: &[u32] = match quality {
        "" => &[0, 4, 7],
        "m" => &[0, 3, 7],
        "dim" => &[0, 3, 6],
        "7" => &[0, 4, 7, 10],
        "m7" => &[0, 3, 7, 10],
        "maj7" => &[0, 4, 7, 11],
        other => {
            log::warn!(target: "ely::chord_pad", "no chord quality {other:?} in {symbol:?}");
            &[0]
        }
    };
    shape.iter().map(|s| (root % 12) + s).collect()
}

/// The x of semitone `s` on the strip, in white key units.
fn place(s: u32) -> f32 {
    const AT: [f32; 12] = [0.5, 1.0, 1.5, 2.0, 2.5, 3.5, 4.0, 4.5, 5.0, 5.5, 6.0, 6.5];
    (s / 12) as f32 * 7.0 + AT[(s % 12) as usize]
}

/// Chord pads: a press strikes a chord; the strum key spreads its tones in time.
#[component]
pub fn ChordPad(props: ChordPadProps, cx: Scope<ChordPadEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S8.0 + space::S4.0,
        Size::Default => space::S9.0,
        Size::Large => space::S9.0 + space::S4.0,
    };
    let ink = move || props.variant.get() == ChordPadVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let chord = move |i: usize| props.chords.with(|c| c.get(i).cloned().unwrap_or_default());
    let (struck, strum, round) = (signal(None::<usize>), signal(false), signal(0u32));
    let lit = move || if ink() { color::signal() } else { color::accent() };
    let pad = move |i: usize| {
        let flash = animated_value(0.0);
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(chord(i)))
            .selected(move || struck.get() == Some(i))
            .on_press(move || {
                struck.set(Some(i));
                round.update(|r| *r += 1);
                flash.set(1.0);
                animate(&flash, 0.0, motion::EMPHASIS, motion::OUT);
                cx.emit(ChordPadEvent::Play(i as u32));
            })
            .relative()
            .flex_1()
            .h(move || touch_height(px(tall())))
            .items_center()
            .justify_center()
            .overflow_hidden()
            .rounded(radius::MICRO)
            .border(move || if struck.get() == Some(i) { stroke::BORDER } else { stroke::HAIRLINE })
            .border_color(move || if struck.get() == Some(i) { lit() } else if ink() { color::inverse_line() } else { color::foreground() })
            .bg(move || if ink() { color::inverse() } else { color::card() })
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(view().absolute().inset(space::S0).bg(lit).bind_opacity(&flash))
            .child(typeset(text(move || chord(i)), text::LEAD).text_color(move || if ink() { color::inverse_foreground() } else { color::foreground() }))
    };
    let unit = space::S4.0;
    let keys = canvas(move || {
        let mut p = Painter::new().stroke_color(nsh_core::prelude::color(color::foreground())).line_width(stroke::HAIRLINE.0).fill_color(nsh_core::prelude::color(color::foreground()));
        for k in 0..=WHITES {
            p = p.begin_path().move_to(k as f32 * unit, 0.0).line_to(k as f32 * unit, space::S6.0).stroke();
        }
        for o in 0..2 {
            for b in [1.0, 2.0, 4.0, 5.0, 6.0] {
                p = p.fill_rect((o as f32 * 7.0 + b) * unit - unit * 0.3, 0.0, unit * 0.6, space::S4.0);
            }
        }
        p
    })
    .absolute()
    .inset(space::S0);
    let dots = move || {
        round.get();
        let notes = struck.get().map(|i| tones(&chord(i))).unwrap_or_default();
        let spread = strum.get_untracked();
        view()
            .absolute()
            .inset(space::S0)
            .children(notes.into_iter().enumerate().map(move |(k, s)| {
                let rise = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
                if !reduce_motion() {
                    rise.keyframes([Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT).delay(if spread { k as f32 * motion::FAST } else { 0.0 }));
                }
                view()
                    .absolute()
                    .left(px(place(s) * unit - space::S1.0))
                    .bottom(space::S1)
                    .size(space::S2)
                    .rounded(radius::PILL)
                    .bg(move || if k == 0 { color::destructive() } else { lit() })
                    .bind_opacity(&rise)
                    .bind_transform(TransformKind::TranslateY, &rise.interpolate(&[0.0, 1.0], &[space::S2.0, 0.0]))
            }))
            .into_element()
    };
    let strum_key = state_transition(nsh_base::button())
        .accessibility_label(move || Some(word(1)))
        .selected(strum)
        .on_press(move || {
            let on = !strum.get_untracked();
            strum.set(on);
            cx.emit(ChordPadEvent::Strum(on));
        })
        .flex_row()
        .items_center()
        .gap(space::S1)
        .px(space::S2)
        .h(touch_height(size::CONTROL_SMALL))
        .rounded(radius::KEY)
        .border(stroke::HAIRLINE)
        .border_color(color::foreground)
        .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
        .child(view().size(space::S2).rounded(radius::PILL).bg(move || if strum.get() { color::signal() } else { color::led_off() }))
        .child(typeset(text(move || word(1)), text::MICRO).text_color(color::foreground));
    let grid = move || {
        let n = props.chords.with(Vec::len);
        view()
            .gap(space::S2)
            .children((0..n.div_ceil(ROW)).map(move |r| view().flex_row().gap(space::S2).children((r * ROW..((r + 1) * ROW).min(n)).map(pad))))
            .into_element()
    };
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .gap(space::S3)
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(space::S3)
                .child(typeset(text(move || word(0).replace("{key}", &props.value.get())), text::LABEL).text_color(color::foreground))
                .child(view().relative().w(px(WHITES as f32 * unit)).h(space::S6).bg(color::card).border_b(stroke::HAIRLINE).border_color(color::foreground).child(keys).child(dynamic(dots)))
                .child(strum_key),
        )
        .child(dynamic(grid))
}
