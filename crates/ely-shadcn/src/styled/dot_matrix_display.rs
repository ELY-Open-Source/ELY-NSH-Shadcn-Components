//! 0318 DotMatrixDisplay: one message at a time in round 5 by 7 dots, running along where it is longer than the display.

use nsh_core::{TransformKind, element::linked_signal, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_min,
    motion::{animate, state_transition},
    styled::{
        knob::paint,
        look::{nearest, ringed, told},
        segment_display::{screen, tones},
    },
    tokens::{color, motion, opacity, space, stroke},
};

/// The look of a [`DotMatrixDisplay`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DotMatrixDisplayVariant {
    /// Dots in the primary color on a card.
    #[default]
    Default,
    /// Light dots on a face in the primary color.
    Filled,
}

/// The props of [`DotMatrixDisplay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DotMatrixDisplayProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The messages, in capitals whatever their case: letters, digits, spaces and `. - : / % + $ ( )`.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// The index of the message shown; the display keeps what was pressed until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DotMatrixDisplayVariant>,
    /// The room a dot takes: 3, 4 or 6 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`DotMatrixDisplay`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DotMatrixDisplayEvent {
    /// A press or an arrow key went on to another message: its index.
    #[args(index)]
    Change(u32),
}

/// The rows of `c`, top first, five dots each with the leftmost in bit 4.
fn glyph(c: char) -> [u8; ROWS] {
    match c {
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        '3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x11, 0x19, 0x15, 0x13, 0x11, 0x11],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x15, 0x0A],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        ' ' => [0; ROWS],
        '.' => [0, 0, 0, 0, 0, 0x0C, 0x0C],
        '-' => [0, 0, 0, 0x1F, 0, 0, 0],
        ':' => [0, 0x0C, 0x0C, 0, 0x0C, 0x0C, 0],
        '/' => [0x01, 0x01, 0x02, 0x04, 0x08, 0x10, 0x10],
        '%' => [0x18, 0x19, 0x02, 0x04, 0x08, 0x13, 0x03],
        '+' => [0, 0x04, 0x04, 0x1F, 0x04, 0x04, 0],
        '$' => [0x04, 0x0F, 0x14, 0x0E, 0x05, 0x1E, 0x04],
        '(' => [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02],
        ')' => [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08],
        other => {
            log::warn!(target: "ely::dot_matrix", "no 5x7 glyph for {other:?}");
            [0x1F, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1F]
        }
    }
}

/// The dots of the display, across and down.
const COLUMNS: usize = 48;
const ROWS: usize = 7;

/// The dots of a letter across, and with the blank one after it.
const LETTER: usize = 5;
const ADVANCE: usize = LETTER + 1;

/// The blank dots between a message that runs along and its next pass.
const PASS: usize = ADVANCE * 3;

/// How long a message that runs along takes a dot, and how long it stands before each pass, in milliseconds.
const PACE: f32 = motion::FAST / 3.0;
const STAND: f32 = motion::TICK;

/// The dots at `at`, columns and rows of `pitch`, as one shape.
fn dots(p: Painter, pitch: f32, at: impl Iterator<Item = (usize, usize)>) -> Painter {
    let r = (pitch - stroke::BORDER.0) / 2.0;
    at.fold(p.begin_path(), |p, (column, row)| {
        let (x, y) = ((column as f32 + 0.5) * pitch, (row as f32 + 0.5) * pitch);
        p.move_to(x + r, y).arc(x, y, r, 0.0, std::f32::consts::TAU)
    })
    .fill()
}

/// A press or Right shows the next message, Left the one before; a message that fits stands still.
#[component]
pub fn DotMatrixDisplay(props: DotMatrixDisplayProps, cx: Scope<DotMatrixDisplayEvent>) -> impl IntoElement {
    let pitch = move || match props.size.get() {
        Size::Small => space::S1.0 - stroke::BORDER.0,
        Size::Default => space::S1.0,
        Size::Large => space::S1_5.0,
    };
    let filled = move || props.variant.get() == DotMatrixDisplayVariant::Filled;
    let offered = told(props.messages);
    let chosen = linked_signal(move || props.value.get());
    let place = move || offered.with(|o| nearest(o, chosen.get() as usize));
    let message = computed(move || offered.with(|o| o.get(place()).and_then(|&i| props.messages.with(|m| m.get(i).cloned()))).unwrap_or_default());
    let step = move |by: i64| {
        let count = offered.with(Vec::len);
        if count < 2 {
            return;
        }
        let to = offered.with(|o| o[(place() as i64 + by).rem_euclid(count as i64) as usize]) as u32;
        chosen.set(to);
        cx.emit(DotMatrixDisplayEvent::Change(to));
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("right", keys, move |_| step(1));
        on_key_with("left", keys, move |_| step(-1));
    });
    let whole = move || COLUMNS as f32 * pitch();
    // What shows of the display on a narrow screen; it moves the message only.
    let seen = signal(f32::INFINITY);
    let ground = canvas(move || dots(Painter::new().fill_color(paint(tones(filled()).1)), pitch(), (0..COLUMNS).flat_map(|column| (0..ROWS).map(move |row| (column, row)))));
    let words = dynamic(move || {
        let (pitch, letters) = (pitch(), message.with(|m| m.to_uppercase().chars().collect::<Vec<char>>()));
        let long = letters.len() * ADVANCE;
        let runs = long as f32 * pitch > whole().min(seen.get()) && !reduce_motion();
        let (travel, light) = (animated_value(0.0), animated_value(0.0));
        animate(&light, 1.0, motion::BASE, motion::OUT);
        if runs {
            let (lap, time) = ((long + PASS) as f32, (long + PASS) as f32 * PACE);
            let stand = Keyframe::at(STAND / (STAND + time), 0.0);
            travel.keyframes([Keyframe::new(0.0), stand, Keyframe::new(-lap * pitch)], KeyframeTiming::new(STAND + time).easing(motion::LINEAR).infinite());
        }
        let drawing = canvas(move || {
            let lit = |from: usize| {
                let letters = &letters;
                (0..letters.len()).flat_map(move |i| {
                    let rows = glyph(letters[i]);
                    (0..ROWS * LETTER).filter(move |d| rows[d / LETTER] & (0x10 >> (d % LETTER)) != 0).map(move |d| (from + i * ADVANCE + d % LETTER, d / LETTER))
                })
            };
            let p = dots(Painter::new().fill_color(paint(tones(filled()).0)), pitch, lit(0));
            if runs { dots(p, pitch, lit(long + PASS)) } else { p }
        });
        let width = if runs { long * 2 + PASS } else { long.max(1) };
        drawing.absolute().top(space::S0).left(space::S0).w(px(width as f32 * pitch)).h(px(ROWS as f32 * pitch)).bind_transform(TransformKind::TranslateX, &travel).bind_opacity(&light)
    });
    let window = view()
        .w(move || px(whole()))
        .max_w(relative(1.0))
        .h(move || px(ROWS as f32 * pitch()))
        .overflow_hidden()
        .on_layout(move |b: &Bounds<Points>| seen.set(b.size.width.0))
        .child(ground.absolute().top(space::S0).left(space::S0).w(move || px(whole())).h(move || px(ROWS as f32 * pitch())))
        .child(words);
    let display = state_transition(screen(filled))
        .role(AccessibilityRole::Button)
        .focusable(true)
        .label(move || if message.with(|m| m.is_empty()) { props.label.get() } else { format!("{}: {}", props.label.get(), message.get()).into() })
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press(move || step(1))
        .cursor(Cursor::Pointer)
        .max_w(relative(1.0))
        .justify_center()
        .min_h(touch_min())
        .p(space::S3)
        .hover(move |s| s.bg(move || if filled() { color::primary().opacity(opacity::HOVER) } else { color::accent() }))
        .focus_visible(ringed)
        .child(window);
    // Hugs the display in a column without leaving the middle of a row.
    view().items_start().flex_shrink(1.0).min_h(auto()).child(display)
}
