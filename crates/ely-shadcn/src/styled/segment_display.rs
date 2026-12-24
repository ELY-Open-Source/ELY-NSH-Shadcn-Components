//! 0317 SegmentDisplay: a reading in seven-segment digits over their unlit ghosts, its unit beside it.

use nsh_core::{canvas::LineJoin, prelude::*};

use crate::{
    Size,
    styled::{knob::paint, look::{card, says}, number_display::YIELD, stat_card::spoken, text::resized},
    tokens::{color, opacity, radius, size, space, stroke, text},
};

/// The look of a [`SegmentDisplay`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SegmentDisplayVariant {
    /// Digits in the primary color on a card.
    #[default]
    Default,
    /// Light digits on a face in the primary color.
    Filled,
}

/// The props of [`SegmentDisplay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SegmentDisplayProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The reading: digits, `-`, a space, `.`, `:` and the letters seven segments can draw.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The unit after the digits; empty shows none.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The places it has, 1 to 16; a shorter reading stands at their right, a longer one takes more.
    #[prop(default = 6)]
    pub places: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SegmentDisplayVariant>,
    /// The digits' height: 24, 40 or 64 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The lit segments of `c`, bits a to g from the top clockwise, then the middle.
fn segments(c: char) -> u8 {
    match c {
        '0' | 'O' => 0x3F,
        '1' => 0x06,
        '2' => 0x5B,
        '3' => 0x4F,
        '4' => 0x66,
        '5' | 'S' => 0x6D,
        '6' => 0x7D,
        '7' => 0x07,
        '8' => 0x7F,
        '9' => 0x6F,
        '-' => 0x40,
        ' ' => 0x00,
        'A' => 0x77,
        'B' | 'b' => 0x7C,
        'C' => 0x39,
        'D' | 'd' => 0x5E,
        'E' => 0x79,
        'F' => 0x71,
        'H' => 0x76,
        'L' => 0x38,
        'P' => 0x73,
        'R' | 'r' => 0x50,
        'T' | 't' => 0x78,
        'U' => 0x3E,
        'o' => 0x5C,
        'N' | 'n' => 0x54,
        other => {
            log::warn!(target: "ely::segment", "no seven-segment glyph for {other:?}");
            0x00
        }
    }
}

/// A place of the display: a digit's lit segments and whether the point after it is lit, or a colon.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Place {
    Digit(u8, bool),
    Colon,
}

/// The places of `value`, unlit ones before it up to `least`.
fn places(value: &str, least: usize) -> Vec<Place> {
    let mut out: Vec<Place> = Vec::new();
    for c in value.chars() {
        match (c, out.last_mut()) {
            ('.', Some(Place::Digit(_, point))) if !*point => *point = true,
            ('.', _) => out.push(Place::Digit(0, true)),
            (':', _) => out.push(Place::Colon),
            (c, _) => out.push(Place::Digit(segments(c), false)),
        }
    }
    let digits = out.iter().filter(|p| **p != Place::Colon).count();
    std::iter::repeat_n(Place::Digit(0, false), least.saturating_sub(digits)).chain(out).collect()
}

/// A digit is drawn this high and scaled to its size.
const HIGH: f32 = 100.0;

/// The width of a digit, of the room after it that holds its point, and of a colon with its own.
const WIDE: f32 = 54.0;
const ROOM: f32 = 18.0;
const COLON: f32 = 26.0;

/// The heights of a colon's dots, as shares of a digit's.
const DOTS: (f32, f32) = (0.32, 0.68);

/// The weight of a segment, the gap where two meet, and how far its corners are rounded.
const WEIGHT: f32 = 12.0;
const SEAM: f32 = 1.5;
const ROUND: f32 = 3.0;

/// The seven segments of a digit, each a hexagon.
fn shapes() -> [[(f32, f32); 6]; 7] {
    let (w, h, k) = (WIDE, HIGH, WEIGHT / 2.0);
    let (m, slim) = (h / 2.0, k - ROUND / 2.0);
    let across = |y: f32| {
        let (from, to) = (k + SEAM + ROUND / 2.0, w - k - SEAM - ROUND / 2.0);
        [(from, y), (from + slim, y - slim), (to - slim, y - slim), (to, y), (to - slim, y + slim), (from + slim, y + slim)]
    };
    let down = |x: f32, from: f32, to: f32| {
        let (from, to) = (from + SEAM + ROUND / 2.0, to - SEAM - ROUND / 2.0);
        [(x, from), (x + slim, from + slim), (x + slim, to - slim), (x, to), (x - slim, to - slim), (x - slim, from + slim)]
    };
    [across(k), down(w - k, k, m), down(w - k, m, h - k), across(h - k), down(k, m, h - k), down(k, k, m), across(m)]
}

/// The width of `places` where a digit is 100 high; the last one needs no room after it unless its point is lit.
fn width(places: &[Place]) -> f32 {
    let all: f32 = places.iter().map(|p| if *p == Place::Colon { COLON } else { WIDE + ROOM }).sum();
    let spare = if matches!(places.last(), Some(Place::Digit(_, false))) { ROOM } else { 0.0 };
    (all - spare).max(WIDE)
}

/// `value` in seven segments, at least `least` places of them, `tall` high where there is room and smaller where there is not; `colon` is how strongly its colons show.
pub(crate) fn digits(
    value: impl Fn() -> String + 'static,
    least: impl Fn() -> usize + 'static,
    tall: impl Fn() -> Points + Copy + 'static,
    colors: impl Fn() -> (AdaptiveColor, AdaptiveColor) + 'static,
    colon: AnimatedValue,
) -> View {
    let places = computed(move || places(&value(), least()));
    let whole = move || places.with(|p| width(p));
    let wide = signal(0.0_f32);
    let drawing = canvas(move || {
        let (lit, unlit) = colors();
        let scale = wide.get() / whole();
        let segment = |p: Painter, x: f32, shape: &[(f32, f32); 6]| {
            let p = p.begin_path().move_to(x + shape[0].0, shape[0].1);
            shape[1..].iter().fold(p, |p, &(to_x, to_y)| p.line_to(x + to_x, to_y)).close_path().fill().stroke()
        };
        let dot = |p: Painter, x: f32, y: f32| p.begin_path().arc(x, y, WEIGHT / 2.0, 0.0, std::f32::consts::TAU).fill();
        let tone = |p: Painter, color: AdaptiveColor| p.fill_color(paint(color)).stroke_color(paint(color));
        let shapes = shapes();
        let base = Painter::new().scale(scale, scale).line_width(ROUND).line_join(LineJoin::Round);
        places.with(|places| {
            places.iter().fold((base, 0.0), |(p, x), place| match *place {
                Place::Digit(bits, point) => {
                    let part = |p: Painter, on: bool| (0..shapes.len()).filter(|k| (bits & (1 << k) != 0) == on).fold(p, |p, k| segment(p, x, &shapes[k]));
                    let p = part(tone(part(tone(p, unlit), false), lit), true);
                    (if point { dot(p, x + WIDE + ROOM / 2.0, HIGH - WEIGHT / 2.0) } else { p }, x + WIDE + ROOM)
                }
                Place::Colon => {
                    let mid = x + (COLON - ROOM) / 2.0;
                    (dot(dot(tone(p, lit).global_alpha(&colon), mid, HIGH * DOTS.0), mid, HIGH * DOTS.1).global_alpha(1.0), x + COLON)
                }
            })
        })
        .0
    });
    view()
        .w(move || tall() * (whole() / HIGH))
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .min_w(space::S0)
        .aspect_ratio(move || whole() / HIGH)
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(drawing.absolute().inset(space::S0))
}

/// The digits' height at `size`: 24, 40 or 64 pt.
pub(crate) fn tall(size: Size) -> Points {
    match size {
        Size::Small => space::S6,
        Size::Default => space::S10,
        Size::Large => space::S16,
    }
}

/// The lit and unlit colors of a display, `filled` in the primary color or on a card.
pub(crate) fn tones(filled: bool) -> (AdaptiveColor, AdaptiveColor) {
    if filled { (color::primary_foreground(), color::primary_foreground().opacity(opacity::TINT)) } else { (color::primary(), color::muted()) }
}

/// The face of a display: a small card, `filled` in the primary color or not.
pub(crate) fn screen(filled: impl Fn() -> bool + Copy + 'static) -> View {
    card(view())
        .rounded(radius::LG)
        .bg(move || if filled() { color::primary() } else { color::card() })
        .border_color(move || if filled() { color::primary() } else { color::border() })
        .text_color(move || if filled() { color::primary_foreground() } else { color::card_foreground() })
}

/// The words beside a reading at `size`, down on the line its digits stand on: muted on a card, light on a filled face.
pub(crate) fn beside(words: Text, size: Prop<Size>, filled: impl Fn() -> bool + 'static) -> Text {
    let style = move || if size.get() == Size::Small { text::CAPTION } else { text::BODY };
    resized(words.number_of_lines(1), style).mb(move || (size::ICON_SMALL - style().line_height).min(space::S0) - stroke::BORDER).text_color(move || if filled() { color::primary_foreground() } else { color::muted_foreground() })
}

/// The digits shrink to the width given; screen readers hear the label, the reading and the unit.
#[component]
pub fn SegmentDisplay(props: SegmentDisplayProps) -> impl IntoElement {
    let filled = move || props.variant.get() == SegmentDisplayVariant::Filled;
    let reading = digits(move || props.value.get().to_string(), move || props.places.get().clamp(1, 16) as usize, move || tall(props.size.get()), move || tones(filled()), animated_value(1.0));
    let unit = dynamic(move || props.unit.with(|u| says(u)).then(|| beside(text(props.unit), props.size, filled).flex_shrink(YIELD).min_w(space::S0)));
    let face = screen(filled)
        .accessible(true)
        .label(move || SharedString::from(spoken([props.label.get(), props.value.with(|v| v.trim().to_string()).into(), props.unit.get()])))
        .flex_row()
        .items_end()
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .gap(space::S2)
        .px(space::S4)
        .py(space::S3)
        .child(reading)
        .child(unit);
    // Hugs the display in a column without leaving the middle of a row.
    view().items_start().flex_shrink(1.0).min_h(auto()).child(face)
}
