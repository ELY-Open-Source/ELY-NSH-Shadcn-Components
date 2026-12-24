//! 0313 DrumPad: pads in rows of four that fire as a finger lands, harder near their middle, and light up as hard as they were hit.

use nsh_core::{element::element_ref, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, control_transition},
    styled::{
        file_list::dotted,
        look::{either, named, ringed, says},
        text::{fill, resized, typeset},
    },
    tokens::{TypeStyle, color, motion, opacity, radius, shadow, space, stroke, text},
};

/// The look of a [`DrumPad`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DrumPadVariant {
    /// Raised pads in the card color.
    #[default]
    Default,
    /// Pads in the primary color.
    Filled,
}

/// The props of [`DrumPad`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DrumPadProps {
    /// The pads' names, four to a row; an empty one leaves its place free.
    #[prop(default)]
    pub pads: Prop<Vec<SharedString>>,
    /// The line under the pads, after the name of the last one hit: `{value}` is how hard, 1 to 127. Then what screen readers call a pad, with `{name}`; empty is its name.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DrumPadVariant>,
    /// The pads' height: 48, 64 or 96 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`DrumPad`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DrumPadEvent {
    /// A pad was hit: its index, and how hard, 1 to 127.
    #[args(pad, velocity)]
    Hit(u32, u32),
}

/// The pads in a row.
const ROW: usize = 4;

/// The hardest hit.
const HARDEST: f32 = 127.0;

/// The share of a hit's strength lost at a pad's upper and lower edge.
const SOFTER: f32 = 0.6;

/// How hard a key or a screen reader hits.
const KEYED: u32 = 100;

/// The pads with a number key.
const NUMBERED: usize = 9;

/// How far a pad sinks while it is held.
const HELD: f32 = 0.97;

/// The height of a pad at `size`.
fn tall(size: Size) -> Points {
    match size {
        Size::Small => space::S12,
        Size::Default => space::S16,
        Size::Large => space::S16 + space::S8,
    }
}

/// The pads named `names` over the last one hit: `line` tells how hard, `spoken` is what screen readers call the pad of a name, and `struck` hears each hit.
pub(crate) fn board(
    names: Prop<Vec<SharedString>>,
    line: impl Fn() -> SharedString + Copy + 'static,
    spoken: impl Fn(SharedString) -> SharedString + Copy + 'static,
    filled: impl Fn() -> bool + Copy + 'static,
    size: Prop<Size>,
    struck: impl Fn(u32, u32) + Copy + 'static,
) -> View {
    let name = move |i: usize| names.with(|p| p.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let last = signal(None::<(usize, u32)>);
    let (pads, within) = (element_ref(), signal(false));
    pads.on_focus_in(move || within.set(true));
    pads.on_focus_out(move || within.set(false));
    let high = move || touch_height(tall(size.get()));
    let words = move || TypeStyle { weight: text::LABEL.weight, ..if is_desktop() && size.get() != Size::Small { text::BODY } else { text::CAPTION } };
    // As many lines as stand under the number, two at most.
    let lines = move || {
        let room = high() - stroke::BORDER * 2.0 - space::S1 - text::CAPTION.line_height - space::S2;
        (room.0 / words().line_height.0).clamp(1.0, 2.0) as u32
    };
    let pad = move |i: usize| {
        let glow = animated_value(0.0);
        let hit = move |velocity: u32| {
            last.set(Some((i, velocity)));
            glow.set(velocity as f32 / HARDEST);
            animate(&glow, 0.0, motion::EMPHASIS, motion::OUT);
            struck(i as u32, velocity);
        };
        effect(move || {
            if within.get() && i < NUMBERED {
                on_key_with(&(i + 1).to_string(), KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| hit(KEYED));
            }
        });
        let light = view()
            .absolute()
            .inset(space::S0)
            .bg(move || if filled() { color::primary_foreground() } else { color::primary() })
            .bind_opacity(&glow.interpolate(&[0.0, 1.0], &[0.0, opacity::RING]));
        let number = typeset(text((i + 1).to_string()), text::CAPTION)
            .absolute()
            .top(space::S1)
            .right(space::S2)
            .tabular_nums()
            .text_color(move || if filled() { color::primary_foreground().opacity(opacity::RING) } else { color::muted_foreground() });
        control_transition(view())
            .role(AccessibilityRole::Button)
            .label(move || either(spoken(name(i)), || name(i)))
            .focusable(true)
            .on_press_down(move |e: &PressEvent| {
                let half = high().0 / 2.0;
                let off = ((e.position.y.0 - half).abs() / half).min(1.0);
                hit((HARDEST * (1.0 - SOFTER * off)).round() as u32);
            })
            .on_press(move |e: &PressEvent| {
                if e.clicks == 0 {
                    hit(KEYED);
                }
            })
            .flex_1()
            .min_w(space::S0)
            .h(high)
            .justify_end()
            .p(space::S2)
            .rounded(radius::LG)
            .border(stroke::BORDER)
            .border_color(move || if filled() { color::primary() } else { color::border() })
            .bg(move || if filled() { color::primary() } else { color::card() })
            .text_color(move || if filled() { color::primary_foreground() } else { color::card_foreground() })
            .shadow(shadow::XS)
            .overflow_hidden()
            .cursor(Cursor::Pointer)
            .active(|s| s.scale(HELD))
            .focus_visible(ringed)
            .child(light)
            .child(number)
            .child(resized(text(move || name(i)).number_of_lines(lines), words))
    };
    let rows = dynamic(move || {
        let count = names.with(Vec::len);
        let row = move |r: usize| {
            let spare = (r * ROW + ROW).saturating_sub(count).min(ROW);
            view().flex_row().gap(space::S2).children((r * ROW..(r * ROW + ROW).min(count)).map(|i| when(move || !name(i).is_empty(), move || pad(i)).otherwise(|| view().flex_1()))).children((0..spare).map(|_| view().flex_1()))
        };
        (0..count.div_ceil(ROW)).map(row).collect::<Vec<_>>()
    });
    let last_hit = move || match last.get().filter(|&(i, _)| !name(i).is_empty()) {
        Some((i, velocity)) => dotted([name(i).to_string(), line().replace("{value}", &velocity.to_string())]),
        None => SharedString::default(),
    };
    let readout = named(last_hit, move || typeset(text(last_hit).number_of_lines(1), text::BODY).tabular_nums().text_color(color::muted_foreground));
    view()
        .w_full()
        .gap(space::S3)
        .style_when(move || names.with(|n| !n.iter().any(|n| says(n))), |s| s.hidden())
        .child(view().element_ref(&pads).gap(space::S2).child(rows))
        .child(view().min_h(text::BODY.line_height).accessible(true).accessibility_live_region(|| nsh_core::LiveRegion::Polite).child(readout))
}

/// A pad fires on touch-down, before the finger lifts; Return, Space and, while a pad has the focus, the keys 1 to 9 fire at a fixed strength.
#[component]
pub fn DrumPad(props: DrumPadProps, cx: Scope<DrumPadEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let spoken = move |name: SharedString| fill(&word(1), &[("name", &name)]);
    let filled = move || props.variant.get() == DrumPadVariant::Filled;
    board(props.pads, move || word(0), spoken, filled, props.size, move |pad, velocity| cx.emit(DrumPadEvent::Hit(pad, velocity)))
}
