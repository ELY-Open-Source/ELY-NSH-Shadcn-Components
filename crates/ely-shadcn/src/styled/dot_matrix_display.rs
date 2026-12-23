//! 0318 DotMatrixDisplay: a 5x7 dot matrix that scrolls its message through the window on the render thread; a press steps to the next message (reference image 4 LCD dot fields, image 2 dot type).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    tokens::{color, motion, radius, space, stroke},
};

/// The look of a [`DotMatrixDisplay`]; `ink` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DotMatrixDisplayVariant {
    /// Accent dots in an ink window.
    #[default]
    Ink,
    /// Ink dots on a bone face.
    Paper,
}

/// The props of [`DotMatrixDisplay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DotMatrixDisplayProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The messages: uppercase letters, digits, a space and `. - : / % +`.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// The message shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DotMatrixDisplayVariant>,
    /// The dot pitch: 3, 4 or 6 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`DotMatrixDisplay`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DotMatrixDisplayEvent {
    /// Another message was chosen.
    #[args(index)]
    Change(u32),
}

/// The rows of `c`, top first, five dots each with the leftmost in bit 4.
fn glyph(c: char) -> [u8; 7] {
    match c {
        '0' | 'O' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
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
        ' ' => [0; 7],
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

/// Dot columns across the window.
const COLUMNS: usize = 48;
/// Glyph columns, one blank between glyphs.
const ADVANCE: usize = 6;

/// A dot matrix: messages wider than the window scroll right to left without end.
#[component]
pub fn DotMatrixDisplay(props: DotMatrixDisplayProps, cx: Scope<DotMatrixDisplayEvent>) -> impl IntoElement {
    let pitch = move || match props.size.get() {
        Size::Small => space::S1.0 - stroke::HAIRLINE.0,
        Size::Default => space::S1.0,
        Size::Large => space::S2.0 - space::S1.0 / 2.0,
    };
    let paper = move || props.variant.get() == DotMatrixDisplayVariant::Paper;
    let at = signal(props.value.get_untracked());
    effect(move || at.set(props.value.get()));
    let count = move || props.messages.with(Vec::len).max(1) as u32;
    let message = move || props.messages.with(|m| m.get(at.get() as usize).cloned().unwrap_or_default());
    let step = move |by: i32| {
        let to = (at.get_untracked() as i32 + by).rem_euclid(count() as i32) as u32;
        at.set(to);
        cx.emit(DotMatrixDisplayEvent::Change(to));
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("right", keys.clone(), move |_| step(1));
        on_key_with("left", keys.clone(), move |_| step(-1));
    });
    let (on, off) = (move || if paper() { color::foreground() } else { color::inverse_accent() }, move || if paper() { color::led_off() } else { color::inverse_line() });
    let window = move || COLUMNS as f32 * pitch();
    let ghost = canvas(move || {
        let (d, mut p) = (pitch(), Painter::new().fill_color(nsh_core::prelude::color(off())));
        for row in 0..7 {
            for col in 0..COLUMNS {
                p = p.fill_rect(col as f32 * d, row as f32 * d, d - stroke::HAIRLINE.0, d - stroke::HAIRLINE.0);
            }
        }
        p
    })
    .absolute()
    .inset(space::S0);
    let strip = move || {
        let (d, chars): (f32, Vec<char>) = (pitch(), message().to_uppercase().chars().collect());
        let wide = (chars.len() * ADVANCE) as f32 * d;
        let travel = animated_value(0.0);
        if wide > window() && !reduce_motion() {
            let ms = (wide + window()) / d * motion::FAST;
            travel.keyframes([Keyframe::new(window()), Keyframe::new(-wide)], KeyframeTiming::new(ms).easing(motion::LINEAR).infinite());
        }
        canvas(move || {
            let mut p = Painter::new().fill_color(nsh_core::prelude::color(on()));
            for (i, c) in chars.iter().enumerate() {
                for (row, bits) in glyph(*c).iter().enumerate() {
                    for col in 0..5 {
                        if bits & (0x10 >> col) != 0 {
                            p = p.fill_rect(((i * ADVANCE + col) as f32) * d, row as f32 * d, d - stroke::HAIRLINE.0, d - stroke::HAIRLINE.0);
                        }
                    }
                }
            }
            p
        })
        .absolute()
        .top(space::S0)
        .left(space::S0)
        .w(px(wide.max(window())))
        .h(px(7.0 * d))
        .bind_transform(TransformKind::TranslateX, &travel)
        .into_element()
    };
    state_transition(view())
        .role(AccessibilityRole::Button)
        .focusable(true)
        .label(move || SharedString::from(format!("{}: {}", props.label.get(), message())))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press(move || step(1))
        .self_start()
        .justify_center()
        .min_h(touch_height(px(0.0)))
        .p(space::S2)
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(move || if paper() { color::foreground() } else { color::inverse() })
        .bg(move || if paper() { color::card() } else { color::inverse() })
        .focus_visible(|s| s.border_color(color::ring))
        .child(view().relative().overflow_hidden().w(move || px(window())).h(move || px(7.0 * pitch())).child(ghost).child(dynamic(strip)))
}
