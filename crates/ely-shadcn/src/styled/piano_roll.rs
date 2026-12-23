//! 0332 PianoRoll: notes on a two-octave pitch by sixteenth grid beside a key strip; a new note draws itself out along its length, a dragged note follows the finger natively and snaps to the grid (reference image 5 graticule, image 3 key strips).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`PianoRoll`]; `paper` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PianoRollVariant {
    /// Ink notes on a bone grid.
    #[default]
    Paper,
    /// Accent notes on an ink grid.
    Ink,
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
    /// The spoken note with `{note}` and `{beat}`, the snap legend and the empty hint.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PianoRollVariant>,
    /// The row height: 8, 12 or 16 pt.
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

/// Pitch rows shown.
const ROWS: u32 = 24;
/// Sixteenth steps in the bar.
const STEPS: u32 = 16;
/// The width of the key strip.
const KEYS: f32 = space::S6.0;

fn sharp(pitch: u32) -> bool {
    matches!(pitch % 12, 1 | 3 | 6 | 8 | 10)
}

/// The note name and octave of a MIDI pitch, middle C as C4.
pub(crate) fn note_name(pitch: u32) -> String {
    const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    format!("{}{}", NAMES[(pitch % 12) as usize], pitch as i32 / 12 - 1)
}

/// A piano roll: a tap on the grid draws or erases a note, a drag moves one; with focus, the arrow keys move the cursor and Enter or Space draws or erases there.
#[component]
pub fn PianoRoll(props: PianoRollProps, cx: Scope<PianoRollEvent>) -> impl IntoElement {
    let row = move || match props.size.get() {
        Size::Small => space::S2.0,
        Size::Default => space::S3.0,
        Size::Large => space::S4.0,
    };
    let ink = move || props.variant.get() == PianoRollVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let low = move || props.value.get().min(127 - ROWS + 1);
    let notes = signal(Vec::<(u32, u32, u32)>::new());
    effect(move || notes.set(props.notes.with(|n| n.chunks_exact(3).map(|c| (c[0], c[1].min(STEPS - 1), c[2].clamp(1, STEPS))).collect())));
    let (wide, fresh, dragging) = (signal(0.0f32), signal(None::<(u32, u32)>), signal(false));
    let col = move || (wide.get() / STEPS as f32).max(1.0);
    let hit = move |pitch: u32, step: u32| notes.with(|n| n.iter().position(|&(p, s, l)| p == pitch && step >= s && step < s + l));
    let tap = move |pitch: u32, step: u32| match untracked(move || hit(pitch, step)) {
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
    };
    let (cursor, focused) = (signal((untracked(low), 0u32)), signal(false));
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        let go = move |dp: i32, ds: i32| {
            let (p, s) = cursor.get_untracked();
            let top = low() + ROWS - 1;
            cursor.set(((p as i32 + dp).clamp(low() as i32, top as i32) as u32, (s as i32 + ds).rem_euclid(STEPS as i32) as u32));
        };
        on_key_with("right", keys.clone(), move |_| go(0, 1));
        on_key_with("left", keys.clone(), move |_| go(0, -1));
        on_key_with("up", keys.clone(), move |_| go(1, 0));
        on_key_with("down", keys.clone(), move |_| go(-1, 0));
    });
    let grid = canvas(move || {
        let (w, r, base) = (wide.get(), row(), low());
        let mut p = Painter::new().fill_color(nsh_core::prelude::color(color::hatch()));
        for k in 0..ROWS {
            if sharp(base + ROWS - 1 - k) {
                p = p.fill_rect(0.0, k as f32 * r, w, r);
            }
        }
        p = p.stroke_color(nsh_core::prelude::color(if ink() { color::inverse_line() } else { color::border() })).line_width(stroke::HAIRLINE.0);
        for s in 0..=STEPS {
            let x = (s as f32 * w / STEPS as f32).min(w - stroke::HAIRLINE.0);
            p = p.line_width(if s % 4 == 0 { stroke::BORDER.0 } else { stroke::HAIRLINE.0 }).begin_path().move_to(x, 0.0).line_to(x, ROWS as f32 * r).stroke();
        }
        p
    })
    .absolute()
    .inset(space::S0);
    let strip = canvas(move || {
        let (r, base) = (row(), low());
        let mut p = Painter::new().stroke_color(nsh_core::prelude::color(color::foreground())).line_width(stroke::HAIRLINE.0);
        for k in 0..ROWS {
            let pitch = base + ROWS - 1 - k;
            let y = k as f32 * r;
            p = if sharp(pitch) { p.fill_color(nsh_core::prelude::color(color::foreground())).fill_rect(0.0, y, KEYS * 0.62, r) } else { p.begin_path().move_to(0.0, y + r).line_to(KEYS, y + r).stroke() };
        }
        p
    })
    .w(px(KEYS))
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
            .label(move || SharedString::from(word(0).replace("{note}", &note_name(pitch)).replace("{beat}", &format!("{}.{}", step / 4 + 1, step % 4 + 1))))
            .absolute()
            .left(px(step as f32 * c + stroke::HAIRLINE.0))
            .top(px((base + ROWS - 1 - pitch) as f32 * r))
            .w(px(w))
            .h(px(r))
            .overflow_hidden()
            .rounded(radius::KEY)
            .bind_transform(TransformKind::TranslateX, &x)
            .bind_transform(TransformKind::TranslateY, &y)
            .pan_values(Some(&x), Some(&y))
            .on_pan_start(move |_: &PanEvent| dragging.set(true))
            .on_pan_end(move |e: &PanEvent| settle(e.value_x.expect("a note's pan binds X"), e.value_y.expect("a note's pan binds Y")))
            .child(
                view()
                    .w_full()
                    .h_full()
                    .bg(move || if ink() { color::inverse_accent() } else { color::foreground() })
                    .border_l(stroke::BORDER)
                    .border_color(color::accent)
                    .bind_transform(TransformKind::TranslateX, &grow.interpolate(&[0.0, 1.0], &[-w, 0.0])),
            )
    };
    let field = view()
        .relative()
        .flex_1()
        .h(move || px(ROWS as f32 * row()))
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
        .child(dynamic(move || view().absolute().inset(space::S0).children(notes.get().into_iter().map(note)).into_element()))
        .child(dynamic(move || {
            let (p, s) = cursor.get();
            focused.get().then(|| view().absolute().left(px(s as f32 * col())).top(px((low() + ROWS - 1 - p) as f32 * row())).w(px(col())).h(px(row())).border(stroke::FOCUS).border_color(color::ring))
        }))
        .child(dynamic(move || notes.with(Vec::is_empty).then(|| view().absolute().inset(space::S0).items_center().justify_center().child(typeset(text(move || word(2)), text::BODY).text_color(color::muted_foreground)))));
    state_transition(view())
        .role(AccessibilityRole::Group)
        .focusable(true)
        .label(props.label)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press(move |e: &PressEvent| {
            if e.clicks == 0 {
                let (p, s) = cursor.get_untracked();
                tap(p, s);
            }
        })
        .w_full()
        .min_h(touch_height(px(0.0)))
        .gap(space::S1)
        .p(space::S2)
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(move || if ink() { color::inverse() } else { color::foreground() })
        .bg(move || if ink() { color::inverse() } else { color::card() })
        .focus_visible(|s| s.border_color(color::ring))
        .child(typeset(text(move || word(1)), text::MICRO).self_end().text_color(move || if ink() { color::inverse_foreground() } else { color::muted_foreground() }))
        .child(view().flex_row().gap(space::S1).child(strip).child(field))
}
