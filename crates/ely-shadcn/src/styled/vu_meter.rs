//! 0320 VuMeter: a dial with a needle for each channel, from -20 to +3 VU, the loudest one read out under them.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::spring,
    styled::{
        fader_bank::{heard, over, signed},
        knob::{paint, radians, spot},
        look::{named, says},
        segment_display::screen,
        text::typeset,
    },
    tokens::{TypeStyle, color, motion, opacity, radius, space, stroke, text},
};

/// The look of a [`VuMeter`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum VuMeterVariant {
    /// Dials in the card color.
    #[default]
    Default,
    /// Dials in the primary color.
    Filled,
}

/// The props of [`VuMeter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VuMeterProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The channels' names, each in the corner of its dial.
    #[prop(default)]
    pub channels: Prop<Vec<SharedString>>,
    /// Each channel's level in VU; the needles stop at -20 and +3.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// The line under the dials: `{value}` is the loudest channel's level; empty shows none.
    #[prop(default)]
    pub readout: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<VuMeterVariant>,
    /// The width of a dial: 128, 176 or 256 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The ends of the scale in VU.
const LOW: f32 = -20.0;
const HIGH: f32 = 3.0;

/// How far the needle swings left and right of the top, in degrees.
const SWING: f32 = 48.0;

/// The marks of the scale in VU, and whether each has its number.
const MARKS: [(f32, bool); 7] = [(-20.0, true), (-10.0, true), (-5.0, true), (-3.0, false), (-1.0, false), (0.0, true), (3.0, true)];

/// The gap in the scale before the zone over 0 VU, in degrees.
const SEAM: f32 = 2.0;

/// The room between the scale and the middle of its numbers, and over them.
const NUMBERS: f32 = space::S4.0;
const HEADROOM: f32 = space::S3.0;

/// How far under a dial's lower edge its needle turns.
const SUNK: f32 = space::S2.0;

/// The width of a dial at `size`.
fn width(size: Size) -> f32 {
    match size {
        Size::Small => space::S16.0 * 2.0,
        Size::Default => space::S16.0 * 2.75,
        Size::Large => space::S16.0 * 4.0,
    }
}

/// Where the needle points at `vu`, in degrees clockwise from the top: the scale is even in volts, so that its upper end is wide.
fn angle(vu: f32) -> f32 {
    let volts = |v: f32| 10_f32.powf(v / 20.0);
    let share = (volts(vu.max(LOW).min(HIGH)) - volts(LOW)) / (volts(HIGH) - volts(LOW));
    (share * 2.0 - 1.0) * SWING
}

/// Dials that wrap onto rows where they do not fit side by side, a mark in each that goes over 0 VU; screen readers hear the label and the loudest level.
#[component]
pub fn VuMeter(props: VuMeterProps) -> impl IntoElement {
    let filled = move || props.variant.get() == VuMeterVariant::Filled;
    let level = move |i: usize| props.values.with(|v| v.get(i).copied().filter(|db| db.is_finite()).unwrap_or(LOW));
    let loudest = move || heard(props.values.with(|v| v.iter().copied().filter(|db| db.is_finite()).fold(f32::NEG_INFINITY, f32::max)), LOW);
    let quiet = move || if filled() { color::primary_foreground().opacity(opacity::HOVER) } else { color::muted_foreground() };
    let hot = move || if filled() { color::primary_foreground() } else { color::destructive() };
    let dot = move || if filled() { color::primary_foreground().opacity(opacity::ERROR_RING) } else { color::input() };
    let caption = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };
    let dial = move |i: usize| {
        let wide = width(props.size.get());
        let (mid, r) = (wide / 2.0, wide / 2.0 - space::S3.0);
        let hub = r + NUMBERS + HEADROOM;
        let needle = animated_value(untracked(|| angle(level(i))));
        effect(move || spring(&needle, angle(level(i)), motion::SNAP));
        let scale = canvas(move || {
            let zero = angle(0.0);
            let at = |degrees: f32| radians(degrees);
            let p = Painter::new()
                .stroke_color(paint(quiet()))
                .line_width(stroke::BORDER.0)
                .begin_path()
                .arc(mid, hub, r, at(-SWING), at(zero - SEAM))
                .stroke()
                .stroke_color(paint(hot()))
                .line_width(space::S1.0)
                .begin_path()
                .arc(mid, hub, r - stroke::LINE.0, at(zero), at(SWING))
                .stroke()
                .line_width(stroke::BORDER.0);
            MARKS.iter().fold(p, |p, &(mark, _)| {
                let ((x, y), (to_x, to_y)) = (spot(mid, r, angle(mark)), spot(mid, r + space::S1.0, angle(mark)));
                let down = hub - mid;
                p.stroke_color(paint(if mark < 0.0 { quiet() } else { hot() })).begin_path().move_to(x, y + down).line_to(to_x, to_y + down).stroke()
            })
        });
        let number = move |&(mark, _): &(f32, bool)| {
            let (x, y) = spot(mid, r + NUMBERS, angle(mark));
            view().absolute().left(px(x)).top(px(y + hub - mid)).size(space::S0).items_center().justify_center().child(
                typeset(text(signed(mark, 0)).whitespace_nowrap(), caption).tabular_nums().text_color(move || if mark < 0.0 { quiet() } else { hot() }),
            )
        };
        let arm = r - space::S1_5.0;
        let hand = view()
            .absolute()
            .left(px(mid) - stroke::LINE / 2.0)
            .top(px(hub - arm))
            .w(stroke::LINE)
            .h(px(arm * 2.0))
            .bind_transform(TransformKind::Rotate, &needle)
            .child(view().h(px(arm)).rounded(radius::FULL).bg(move || if filled() { color::primary_foreground() } else { color::primary() }));
        let title = move || props.channels.with(|c| c.get(i).cloned().unwrap_or_default());
        let name = named(title, move || typeset(text(title).number_of_lines(1), caption).text_color(quiet));
        let inside = view()
            .w(px(wide))
            .h(px(hub - SUNK))
            .overflow_hidden()
            .child(scale.absolute().inset(space::S0))
            .children(MARKS.iter().filter(|(_, numbered)| *numbered).map(number).collect::<Vec<_>>())
            .child(hand)
            .child(view().absolute().left(space::S3).right(space::S8).bottom(space::S2).child(name))
            .child(over(move || level(i) > 0.0, dot).absolute().right(space::S2_5).bottom(space::S2));
        screen(filled).child(inside)
    };
    let line = move || SharedString::from(props.readout.with(|r| r.replace("{value}", &signed(loudest(), 1))));
    let count = computed(move || props.values.with(Vec::len).max(props.channels.with(Vec::len)));
    let dials = dynamic(move || {
        view().flex_row().flex_wrap().gap(space::S3).children((0..count.get()).map(dial))
    });
    let readout = dynamic(move || props.readout.with(|r| says(r)).then(|| typeset(text(line).number_of_lines(1), text::LABEL).tabular_nums().text_color(color::foreground)));
    view().accessible(true).role(AccessibilityRole::Image).label(move || SharedString::from(format!("{} {}", props.label.get(), line()).trim().to_string())).gap(space::S2).child(dials).child(readout)
}
