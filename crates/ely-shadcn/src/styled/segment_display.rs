//! 0317 SegmentDisplay: a seven-segment readout drawn segment by segment over its unlit ghost; a changed digit flashes its cell (reference image 4 LCD readouts, image 2 segment legends).

use nsh_core::prelude::*;

use crate::{
    Size,
    motion::animate,
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`SegmentDisplay`]; `led` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SegmentDisplayVariant {
    /// Accent segments in an ink window.
    #[default]
    Led,
    /// Ink segments on a bone face.
    Lcd,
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
    /// How many digit cells the window holds; the reading is right-aligned.
    #[prop(default = 6)]
    pub places: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SegmentDisplayVariant>,
    /// The digit height: 24, 40 or 64 pt.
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

/// One cell: its segments and whether the point after it is lit.
fn cells(value: &str, places: usize) -> Vec<(u8, bool)> {
    let mut out: Vec<(u8, bool)> = Vec::new();
    for c in value.chars() {
        match (c, out.last_mut()) {
            ('.' | ':', Some(last)) => last.1 = true,
            ('.' | ':', None) => out.push((0, true)),
            (c, _) => out.push((segments(c), false)),
        }
    }
    let pad = places.saturating_sub(out.len());
    std::iter::repeat_n((0, false), pad).chain(out).collect()
}

fn tall(size: Size) -> f32 {
    match size {
        Size::Small => space::S5.0,
        Size::Default => space::S7.0,
        Size::Large => space::S9.0,
    }
}

/// The seven segment polygons of a cell `w` wide and `h` tall, each a hexagon `t` thick.
fn shapes(w: f32, h: f32, t: f32) -> [[(f32, f32); 6]; 7] {
    let (m, k) = (h / 2.0, t / 2.0);
    let across = |y: f32| [(k, y), (t, y - k), (w - t, y - k), (w - k, y), (w - t, y + k), (t, y + k)];
    let down = |x: f32, y0: f32, y1: f32| [(x, y0 + k), (x + k, y0 + t), (x + k, y1 - t), (x, y1 - k), (x - k, y1 - t), (x - k, y0 + t)];
    [across(k), down(w - k, k, m), down(w - k, m, h - k), across(h - k), down(k, m, h - k), down(k, k, m), across(m)]
}

/// A seven-segment display, its digits shrinking to the width given; screen readers hear the label, reading and unit.
#[component]
pub fn SegmentDisplay(props: SegmentDisplayProps) -> impl IntoElement {
    let lcd = move || props.variant.get() == SegmentDisplayVariant::Lcd;
    let full = move || tall(props.size.get());
    let fit = signal(None::<f32>);
    let h = move || fit.get().map_or_else(full, |w| ((w - space::S2.0) / 0.55).min(full()));
    let places = move || props.places.get().clamp(1, 16) as usize;
    let cell = move |i: usize| {
        let at = computed(move || props.value.with(|v| cells(v, places()).get(i).copied().unwrap_or_default()));
        let (flash, last) = (animated_value(0.0), signal(at.get_untracked()));
        effect(move || {
            let now = at.get();
            if now != last.get_untracked() {
                last.set(now);
                if !reduce_motion() {
                    flash.set(1.0);
                    animate(&flash, 0.0, motion::SLOW, motion::OUT);
                }
            }
        });
        let face = canvas(move || {
            let (height, (bits, point)) = (h(), at.get());
            let (w, t) = (height * 0.55, height / 9.0);
            let (on, off) = if lcd() { (color::foreground(), color::led_off()) } else { (color::inverse_accent(), color::inverse_line()) };
            let mut p = Painter::new();
            for (k, shape) in shapes(w, height, t).iter().enumerate() {
                let lit = bits & (1 << k) != 0;
                p = p.fill_color(nsh_core::prelude::color(if lit { on } else { off })).begin_path().move_to(shape[0].0, shape[0].1);
                for &(x, y) in &shape[1..] {
                    p = p.line_to(x, y);
                }
                p = p.close_path().fill();
            }
            p.fill_color(nsh_core::prelude::color(if point { on } else { off })).fill_rect(w + t / 2.0, height - t, t, t)
        })
        .w_full()
        .h(move || px(h()));
        view()
            .relative()
            .w(move || px(full() * 0.55 + space::S2.0))
            .flex_shrink(1.0)
            .min_w(space::S0)
            .on_layout(move |b: &Bounds<Points>| if i == 0 { fit.set(Some(b.size.width.0)) })
            .child(face)
            .child(view().absolute().inset(space::S0).border_b(stroke::BORDER).border_color(color::accent).bind_opacity(&flash))
    };
    view()
        .accessible(true)
        .label(move || SharedString::from(format!("{} {} {}", props.label.get(), props.value.get(), props.unit.get()).trim().to_string()))
        .flex_row()
        .items_end()
        .self_start()
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .min_h(auto())
        .gap(space::S2)
        .px(space::S3)
        .py(space::S2)
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(move || if lcd() { color::foreground() } else { color::inverse() })
        .bg(move || if lcd() { color::card() } else { color::inverse() })
        .child(dynamic(move || view().flex_row().flex_shrink(1.0).min_w(space::S0).gap(space::S1).children((0..places()).map(cell)).into_element()))
        .child(dynamic(move || {
            (!props.unit.with(|u| u.is_empty())).then(|| typeset(text(props.unit), text::LABEL).text_color(move || if lcd() { color::muted_foreground() } else { color::inverse_foreground() }))
        }))
}
