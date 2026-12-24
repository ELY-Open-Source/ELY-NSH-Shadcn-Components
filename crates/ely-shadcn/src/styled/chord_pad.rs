//! 0339 ChordPad: chords to strike in rows of four, the tones of the last one marked on a small keyboard over them.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::animate,
    styled::{
        button::{ButtonVariant, face},
        keyboard::sounding,
        knob::paint,
        look::{named, says, told},
        piano_roll::{SHARP, seam, sharp},
        qr_code::{dark, light},
        text::{fill, typeset},
        toggle_button::{ToggleButtonVariant, toggle_button},
    },
    tokens::{color, motion, opacity, radius, space, stroke, text},
};

/// The look of a [`ChordPad`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ChordPadVariant {
    /// Pads with a border.
    #[default]
    Outline,
    /// Pads with a quiet fill.
    Secondary,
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
    /// The key readout with `{key}` and the strum button's name.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ChordPadVariant>,
    /// The height of a pad: 48, 64 or 80 pt.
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

/// Pads in a row.
const ROW: usize = 4;

/// Natural keys on the small keyboard, two octaves.
const NATURALS: usize = 14;

/// The width of a natural key on it, and the length of the keys.
const KEY: Points = space::S4;
const LONG: Points = space::S10;

/// The side of the mark on a tone.
const MARK: Points = space::S2;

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

/// The middle of the key of semitone `s` on the small keyboard, in natural keys.
fn place(s: u32) -> f32 {
    const AT: [f32; 12] = [0.5, 1.0, 1.5, 2.0, 2.5, 3.5, 4.0, 4.5, 5.0, 5.5, 6.0, 6.5];
    (s / 12) as f32 * 7.0 + AT[(s % 12) as usize]
}

/// A struck pad flashes; with strum on, the tones of its chord follow one another.
#[component]
pub fn ChordPad(props: ChordPadProps, cx: Scope<ChordPadEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S12,
        Size::Default => space::S16,
        Size::Large => space::S16 + space::S4,
    };
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let chord = move |i: usize| props.chords.with(|c| c.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let (struck, strum, round) = (signal(None::<usize>), signal(false), signal(0u32));
    let pad = move |i: usize| {
        let flash = animated_value(0.0);
        let on = move || struck.get() == Some(i);
        let button = nsh_base::button()
            .accessibility_label(move || Some(chord(i)))
            .selected(on)
            .on_press(move || {
                struck.set(Some(i));
                round.update(|r| *r += 1);
                flash.set(opacity::REST);
                animate(&flash, 0.0, motion::EMPHASIS, motion::OUT);
                cx.emit(ChordPadEvent::Play(i as u32));
            })
            .relative()
            .flex_1()
            .h(move || touch_height(tall()))
            .items_center()
            .justify_center()
            .overflow_hidden();
        face(button, move || if props.variant.get() == ChordPadVariant::Outline { ButtonVariant::Outline } else { ButtonVariant::Secondary })
            .rounded(|| radius::LG)
            .style_when(on, |s| s.bg(color::accent).border_color(color::primary))
            .child(view().absolute().inset(space::S0).bg(color::primary).bind_opacity(&flash))
            .child(typeset(text(move || chord(i)).number_of_lines(1), text::TITLE))
    };
    let keys = canvas(move || {
        let p = Painter::new().line_width(stroke::BORDER.0).stroke_color(paint(seam())).fill_color(paint(dark()));
        let p = (1..NATURALS).fold(p, |p, k| p.begin_path().move_to(KEY.0 * k as f32, 0.0).line_to(KEY.0 * k as f32, LONG.0).stroke());
        (0..24).filter(|s| sharp(*s)).fold(p, |p, s| {
            let area = Bounds::new(Point::new(KEY * (place(s) - SHARP / 2.0), -radius::CHECK), nsh_core::Size::new(KEY * SHARP, LONG * SHARP + radius::CHECK));
            p.begin_path().round_rect(area, stroke::LINE).fill()
        })
    })
    .absolute()
    .inset(space::S0);
    let marks = move || {
        round.get();
        let notes = struck.get().map(chord).filter(|c| says(c)).map(|c| tones(&c)).unwrap_or_default();
        let spread = strum.get_untracked();
        view()
            .absolute()
            .inset(space::S0)
            .children(notes.into_iter().enumerate().map(move |(k, s)| {
                let rise = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
                if !reduce_motion() {
                    rise.keyframes([Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT).delay(if spread { k as f32 * motion::FAST } else { 0.0 }));
                }
                let bottom = if sharp(s) { LONG * (1.0 - SHARP) + stroke::LINE } else { space::S1 };
                view()
                    .absolute()
                    .left(KEY * place(s) - MARK / 2.0)
                    .bottom(bottom)
                    .size(MARK)
                    .rounded(radius::FULL)
                    .border(stroke::LINE)
                    .border_color(sounding)
                    .bg(if k == 0 { sounding } else { light })
                    .bind_opacity(&rise)
                    .bind_transform(TransformKind::TranslateY, &rise.interpolate(&[0.0, 1.0], &[space::S2.0, 0.0]))
            }))
            .into_element()
    };
    let strummer = move || toggle_button().label(move || word(1)).pressed(move || strum.get()).variant(ToggleButtonVariant::Outline).size(Size::Small).on_change(move |on: &bool| {
        strum.set(*on);
        cx.emit(ChordPadEvent::Strum(*on));
    });
    let offered = told(props.chords);
    let grid = move || {
        let rows: Vec<Vec<usize>> = offered.with(|o| o.chunks(ROW).map(<[usize]>::to_vec).collect());
        view()
            .gap(space::S2)
            .children(rows.into_iter().map(move |row| view().flex_row().gap(space::S2).children(row.into_iter().map(pad))))
            .into_element()
    };
    let keyboard = view().relative().w(KEY * NATURALS as f32 + stroke::BORDER * 2.0).h(LONG + stroke::BORDER * 2.0).overflow_hidden().rounded(radius::SM).border(stroke::BORDER).border_color(color::border).bg(light).child(keys).child(dynamic(marks));
    let key = move || fill(&word(0), &[("key", &props.value.get())]);
    let head = view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(space::S3)
        .child(keyboard)
        .child(named(key, move || typeset(text(key).number_of_lines(1), text::LABEL).flex_grow(1.0).flex_shrink(1.0).text_color(color::foreground)))
        .child(named(move || word(1), strummer));
    view().role(AccessibilityRole::Group).label(props.label).w_full().gap(space::S3).child(head).child(dynamic(grid))
}
