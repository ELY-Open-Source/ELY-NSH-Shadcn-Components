//! 0078 ProgressRing: a ring of ticks with a vermilion arc sweeping to the value and the readout in the middle (reference image 4 0301 KNOB tick ring, image 6 CONTEXTWINDOWMETER).

use std::f32::consts::PI;

use nsh_core::prelude::*;

use crate::{
    Size,
    motion::animate,
    styled::{text::typeset, text_field::caption},
    tokens::{TypeStyle, color, motion, space, stroke, text},
};

/// The look of a [`ProgressRing`]; `ticks` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ProgressRingVariant {
    /// Sixty hairline ticks, every fifth long, the arc inside them (image 4 0301 KNOB).
    #[default]
    Ticks,
    /// Twelve heavy segments lit up to the value, a clock face.
    Segments,
}

/// The props of [`ProgressRing`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressRingProps {
    /// What fills, under the ring; screen readers name it by this.
    pub label: Prop<SharedString>,
    /// How far, 0 to 100.
    #[prop(default)]
    pub value: Prop<f64>,
    /// The readout in the middle: `{value}` is the rounded percentage.
    #[prop(default)]
    pub format: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ProgressRingVariant>,
    /// The ring: 64, 48 or 96 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The ring side and readout type at `size`.
fn metrics(size: Size) -> (f32, TypeStyle) {
    match size {
        Size::Small => (space::S8.0, text::LABEL),
        Size::Default => (space::S9.0, text::TITLE),
        Size::Large => (space::S9.0 + space::S6.0, text::READOUT),
    }
}

/// A ring; the arc sweeps to a new value over `SLOW` from twelve o'clock.
#[component]
pub fn ProgressRing(props: ProgressRingProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let share = move || (props.value.get().clamp(0.0, 100.0) / 100.0) as f32;
    let sweep = animated_value(share());
    effect(move || animate(&sweep, share(), motion::SLOW, motion::OUT));
    let top = -PI / 2.0;
    let end = sweep.interpolate(&[0.0, 1.0], &[top, top + 2.0 * PI]);
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let ring = canvas(move || {
        let side = metrics(size.get()).0;
        let (mid, r) = (side / 2.0, side / 2.0 - stroke::BORDER.0);
        let mut p = Painter::new();
        match variant.get() {
            ProgressRingVariant::Ticks => {
                p = p.line_width(stroke::HAIRLINE.0);
                for i in 0..60 {
                    let a = top + i as f32 * PI / 30.0;
                    let long = i % 5 == 0;
                    let inner = r - if long { space::S2.0 } else { space::S1.0 };
                    p = p
                        .stroke_color(paint(if long { color::foreground() } else { color::muted_foreground() }))
                        .begin_path()
                        .move_to(mid + inner * a.cos(), mid + inner * a.sin())
                        .line_to(mid + r * a.cos(), mid + r * a.sin())
                        .stroke();
                }
                let band = r - space::S3.0;
                p.line_width(space::S1.0)
                    .stroke_color(paint(color::led_off()))
                    .begin_path()
                    .arc(mid, mid, band, 0.0, 2.0 * PI)
                    .stroke()
                    .stroke_color(paint(color::accent()))
                    .begin_path()
                    .arc(mid, mid, band, top, &end)
                    .stroke()
            }
            ProgressRingVariant::Segments => {
                let lit = (share() * 12.0).round() as usize;
                p = p.line_width(space::S2.0);
                for i in 0..12 {
                    let a = top + i as f32 * PI / 6.0;
                    p = p
                        .stroke_color(paint(if i < lit { color::accent() } else { color::led_off() }))
                        .begin_path()
                        .arc(mid, mid, r - space::S1.0, a + 0.06, a + PI / 6.0 - 0.06)
                        .stroke();
                }
                p
            }
        }
    })
    .size(move || px(metrics(size.get()).0));
    let readout = move || SharedString::from(props.format.with(|f| f.replace("{value}", &format!("{:.0}", props.value.get().clamp(0.0, 100.0)))));
    nsh_base::progress()
        .value(move || props.value.get().clamp(0.0, 100.0) as f32)
        .accessibility_label(move || Some(props.label.get()))
        .track_style(|s| s.h(space::S0).overflow_hidden())
        .items_center()
        .gap(space::S2)
        .child(
            view()
                .relative()
                .items_center()
                .justify_center()
                .child(ring)
                .child(view().absolute().child(dynamic(move || typeset(text(readout), metrics(size.get()).1).text_color(color::foreground)))),
        )
        .child(caption(text(props.label).number_of_lines(1)))
}
