//! 0332 PianoRoll: the notes of a bar over two octaves beside their keys; a tap draws or erases one, a drag moves it.

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::animate,
    styled::{
        form::frame,
        knob::paint,
        look::{named, says},
        qr_code::{dark, light},
        text::{fill, measure, typeset},
    },
    tokens::{color, motion, opacity, radius, space, stroke, text},
};

/// The look of a [`PianoRoll`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PianoRollVariant {
    /// In a card.
    #[default]
    Default,
    /// No card around it.
    Plain,
}

/// The props of [`PianoRoll`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PianoRollProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The notes as flat triples: MIDI pitch, start step 0 to 15, length in steps.
    #[prop(default)]
    pub notes: Prop<Vec<u32>>,
    /// The lowest MIDI pitch shown; two octaves show above it.
    #[prop(default = 60)]
    pub value: Prop<u32>,
    /// What screen readers say for a note, with `{note}` and `{beat}`; the snap legend; the hint while there are no notes.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PianoRollVariant>,
    /// The height of a pitch: 8, 12 or 16 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`PianoRoll`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PianoRollEvent {
    /// A tap drew a one-step note.
    #[args(pitch, step)]
    Add(u32, u32),
    /// A tap erased the note.
    #[args(pitch, step)]
    Remove(u32, u32),
    /// A drag moved the note.
    #[args(pitch, step, to_pitch, to_step)]
    Move(u32, u32, u32, u32),
}

/// Pitches shown.
const ROWS: u32 = 24;

/// Beats in the bar.
const BEATS: u32 = 4;

/// Sixteenth steps in the bar.
const STEPS: u32 = 16;

/// The length of the keys.
const KEYS: Points = space::S8;

/// How much of a natural key a sharp takes, along it and across.
pub(crate) const SHARP: f32 = 0.6;

/// Whether the key `semitones` above a C is a sharp.
pub(crate) fn sharp(semitones: u32) -> bool {
    matches!(semitones % 12, 1 | 3 | 6 | 8 | 10)
}

/// The line between two natural keys.
pub(crate) fn seam() -> AdaptiveColor {
    dark().opacity(opacity::REST)
}

/// The note name and octave of a MIDI pitch, middle C as C4.
pub(crate) fn note_name(pitch: u32) -> String {
    const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    format!("{}{}", NAMES[(pitch % 12) as usize], (pitch / 12) as i32 - 1)
}

/// A dragged note follows the finger and snaps to the grid; with the focus, the arrow keys move a cursor, Shift takes the note under it along, and Enter or Space draws or erases there.
#[component]
pub fn PianoRoll(props: PianoRollProps, cx: Scope<PianoRollEvent>) -> impl IntoElement {
    let row = move || match props.size.get() {
        Size::Small => space::S2.0,
        Size::Default => space::S3.0,
        Size::Large => space::S4.0,
    };
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let low = move || props.value.get().min(127 - ROWS + 1);
    let notes = signal(Vec::<(u32, u32, u32)>::new());
    effect(move || notes.set(props.notes.with(|n| n.chunks_exact(3).map(|c| (c[0], c[1].min(STEPS - 1), c[2])).map(|(p, s, l)| (p, s, l.clamp(1, STEPS - s))).collect())));
    let (wide, fresh, dragging) = (signal(0.0f32), signal(None::<(u32, u32)>), signal(false));
    let col = move || (wide.get() / STEPS as f32).max(1.0);
    let cursor = signal((untracked(low), 0u32));
    // Where the cursor stands: on the rows there are.
    let under = move || (cursor.get().0.clamp(low(), low() + ROWS - 1), cursor.get().1);
    let hit = move |pitch: u32, step: u32| notes.with(|n| n.iter().position(|&(p, s, l)| p == pitch && step >= s && step < s + l));
    let tap = move |pitch: u32, step: u32| {
        cursor.set((pitch, step));
        match untracked(move || hit(pitch, step)) {
            Some(i) => {
                let (p, s, _) = notes.with_untracked(|n| n[i]);
                notes.update(|n| {
                    n.remove(i);
                });
                cx.emit(PianoRollEvent::Remove(p, s));
            }
            None => {
                notes.update(|n| n.push((pitch, step, 1)));
                fresh.set(Some((pitch, step)));
                cx.emit(PianoRollEvent::Add(pitch, step));
            }
        }
    };
    // Moves note `i` with the cursor on it, as far as the rows and the bar go.
    let carry = move |i: usize, dp: i32, ds: i32| {
        let (pitch, step, len) = notes.with_untracked(|n| n[i]);
        let base = untracked(low);
        let to_step = (step as i32 + ds).clamp(0, (STEPS - len) as i32) as u32;
        let to_pitch = (pitch as i32 + dp).clamp(base as i32, (base + ROWS - 1) as i32) as u32;
        if (to_pitch, to_step) != (pitch, step) {
            notes.update(|n| n[i] = (to_pitch, to_step, len));
            let at = untracked(under).1;
            cursor.set((to_pitch, at - step + to_step));
            cx.emit(PianoRollEvent::Move(pitch, step, to_pitch, to_step));
        }
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        let go = move |dp: i32, ds: i32| {
            let (p, s) = untracked(under);
            let top = low() + ROWS - 1;
            cursor.set(((p as i32 + dp).clamp(low() as i32, top as i32) as u32, (s as i32 + ds).rem_euclid(STEPS as i32) as u32));
        };
        for (key, held, dp, ds) in [("right", "shift+right", 0, 1), ("left", "shift+left", 0, -1), ("up", "shift+up", 1, 0), ("down", "shift+down", -1, 0)] {
            on_key_with(key, keys, move |_| go(dp, ds));
            on_key_with(held, keys, move |_| {
                let (p, s) = untracked(under);
                if let Some(i) = untracked(move || hit(p, s)) {
                    carry(i, dp, ds);
                }
            });
        }
    });
    let grid = canvas(move || {
        let (w, r, low) = (wide.get(), row(), low());
        let line = |p: Painter, from: (f32, f32), to: (f32, f32)| p.begin_path().move_to(from.0, from.1).line_to(to.0, to.1).stroke();
        let p = (0..ROWS).filter(|k| sharp(low + ROWS - 1 - k)).fold(Painter::new().fill_color(paint(color::muted())), |p, k| p.fill_rect(0.0, k as f32 * r, w, r));
        let p = (1..STEPS).fold(p.line_width(stroke::BORDER.0), |p, s| {
            let (x, beat) = (s as f32 * w / STEPS as f32, s % (STEPS / BEATS) == 0);
            line(p.stroke_color(paint(if beat { color::input() } else { color::border().opacity(opacity::VEIL) })), (x, 0.0), (x, ROWS as f32 * r))
        });
        (1..ROWS).filter(|k| (low + ROWS - k) % 12 == 0).fold(p.stroke_color(paint(color::input())), |p, k| line(p, (0.0, k as f32 * r), (w, k as f32 * r)))
    })
    .absolute()
    .inset(space::S0);
    let keys = canvas(move || {
        let (r, low) = (row(), low());
        let ground = Painter::new().fill_color(paint(light())).fill_rect(0.0, 0.0, KEYS.0, ROWS as f32 * r);
        (0..ROWS).fold(ground.fill_color(paint(dark())).stroke_color(paint(seam())).line_width(stroke::BORDER.0), |p, k| {
            let (pitch, y) = (low + ROWS - 1 - k, k as f32 * r);
            let seam = |p: Painter, x: f32, y: f32| p.begin_path().move_to(x, y).line_to(KEYS.0, y).stroke();
            if sharp(pitch) {
                let area = Bounds::new(Point::new(-radius::CHECK, px(y)), nsh_core::Size::new(KEYS * SHARP + radius::CHECK, px(r)));
                seam(p, KEYS.0 * SHARP, y + r / 2.0).begin_path().round_rect(area, stroke::LINE).fill()
            } else if matches!(pitch % 12, 0 | 5) {
                seam(p, 0.0, y + r)
            } else {
                p
            }
        })
    })
    .w(KEYS)
    .h(move || px(ROWS as f32 * row()));
    let note = move |(pitch, step, len): (u32, u32, u32)| {
        let (r, c, base) = (row(), col(), low());
        let (x, y) = (animated_value(0.0), animated_value(0.0));
        let grow = animated_value(1.0);
        if fresh.get_untracked() == Some((pitch, step)) && !reduce_motion() {
            grow.set(0.0);
            animate(&grow, 1.0, motion::SLOW, motion::OUT);
        }
        let w = len as f32 * c - stroke::BORDER.0;
        let settle = move |dx: f32, dy: f32| {
            let to_step = (step as i32 + (dx / c).round() as i32).clamp(0, (STEPS - len) as i32) as u32;
            let to_pitch = (pitch as i32 - (dy / r).round() as i32).clamp(base as i32, (base + ROWS - 1) as i32) as u32;
            animate(&x, (to_step as f32 - step as f32) * c, motion::FAST, motion::OUT);
            animate(&y, (pitch as f32 - to_pitch as f32) * r, motion::FAST, motion::OUT);
            if (to_pitch, to_step) != (pitch, step) {
                notes.update(|n| {
                    if let Some(at) = n.iter().position(|&m| m == (pitch, step, len)) {
                        n[at] = (to_pitch, to_step, len);
                    }
                });
                cx.emit(PianoRollEvent::Move(pitch, step, to_pitch, to_step));
            }
        };
        view()
            .accessible(true)
            .label(move || if word(0).is_empty() { note_name(pitch).into() } else { fill(&word(0), &[("note", &note_name(pitch)), ("beat", &format!("{}.{}", step / BEATS + 1, step % BEATS + 1))]) })
            .absolute()
            .left(px(step as f32 * c + stroke::BORDER.0))
            .top(px((base + ROWS - 1 - pitch) as f32 * r) + stroke::BORDER)
            .w(px(w))
            .h(px(r) - stroke::BORDER * 2.0)
            .overflow_hidden()
            .rounded(radius::CHECK)
            .cursor(Cursor::Grab)
            .bind_transform(TransformKind::TranslateX, &x)
            .bind_transform(TransformKind::TranslateY, &y)
            .pan_values(Some(&x), Some(&y))
            .on_pan_start(move |_: &PanEvent| dragging.set(true))
            .on_pan_end(move |e: &PanEvent| settle(e.value_x.expect("a note's pan binds X"), e.value_y.expect("a note's pan binds Y")))
            .child(view().size_full().rounded(radius::CHECK).bg(color::primary).bind_transform(TransformKind::TranslateX, &grow.interpolate(&[0.0, 1.0], &[-w, 0.0])))
    };
    let spot = view()
        .absolute()
        .left(move || px(under().1 as f32 * col()))
        .top(move || px((low() + ROWS - 1 - under().0) as f32 * row()))
        .w(move || px(col()))
        .h(move || px(row()))
        .rounded(radius::CHECK)
        .pointer_events(PointerEvents::None)
        .group_focus_visible(|s| s.inset_ring(stroke::LINE).inset_ring_color(color::ring));
    let hint = move || {
        let words = typeset(text(move || word(2)), text::BODY).px(space::S3).py(space::S1_5).rounded(radius::MD).border(stroke::BORDER).border_color(color::border).bg(color::card).text_color(color::muted_foreground);
        view().absolute().inset(space::S0).items_center().justify_center().pointer_events(PointerEvents::None).child(words)
    };
    let field = view()
        .relative()
        .flex_1()
        .h(move || touch_height(px(ROWS as f32 * row())))
        .overflow_hidden()
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .on_press_up(move |e: &PressEvent| {
            if dragging.get_untracked() {
                dragging.set(false);
                return;
            }
            let step = ((e.position.x.0 / col()).floor() as u32).min(STEPS - 1);
            let pitch = low() + ROWS - 1 - ((e.position.y.0 / row()).floor() as u32).min(ROWS - 1);
            tap(pitch, step);
        })
        .child(grid)
        .child(dynamic(move || view().absolute().inset(space::S0).children(notes.get().into_iter().filter(|n| (low()..low() + ROWS).contains(&n.0)).map(note)).into_element()))
        .child(spot)
        .child(dynamic(move || (notes.with(Vec::is_empty) && !word(2).is_empty()).then(hint)));
    let caption = |words: Text| typeset(words, text::CAPTION).tabular_nums().text_color(color::muted_foreground);
    // The legend stands over the numbers where the last beat has no room for both.
    let crowded = move || wide.get() > 0.0 && !word(1).is_empty() && measure(&word(1), text::CAPTION) + space::S4.0 > wide.get() / BEATS as f32;
    let beats = view()
        .flex_row()
        .style_when(crowded, |s| s.pt(text::CAPTION.line_height))
        .pl(KEYS + stroke::BORDER * 2.0)
        .children((1..=BEATS).map(|beat| caption(text(beat.to_string())).flex_1()))
        .child(view().absolute().top(space::S0).right(space::S0).child(named(move || word(1), move || caption(text(move || word(1))))));
    let roll = view()
        .flex_row()
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::border)
        .overflow_hidden()
        .child(keys)
        .child(view().w(stroke::BORDER).bg(color::border))
        .child(field);
    frame(view(), move || props.variant.get() == PianoRollVariant::Plain)
        .group()
        .role(AccessibilityRole::Group)
        .focusable(true)
        .label(props.label)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press(move |e: &PressEvent| {
            if e.clicks == 0 {
                let (p, s) = untracked(under);
                tap(p, s);
            }
        })
        .child(view().gap(space::S1).child(beats).child(roll))
}
