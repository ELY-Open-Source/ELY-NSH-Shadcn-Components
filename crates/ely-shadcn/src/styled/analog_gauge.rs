//! 0324 AnalogGauge: a reading on a dial with a needle that swings past it and settles, the ends of its scale named.

use nsh_core::{TransformKind, element::Spring, prelude::*};

use crate::{
    Size,
    motion::spring,
    styled::{
        knob::{paint, radians, spot},
        line_chart::figure as number,
        look::{named, says},
        segment_display::{screen, tones},
        stat_card::spoken,
        text::typeset,
    },
    tokens::{TypeStyle, color, motion, opacity, radius, shadow, space, stroke, text},
};

/// The look of an [`AnalogGauge`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AnalogGaugeVariant {
    /// A face in the card color.
    #[default]
    Default,
    /// A face in the primary color.
    Filled,
}

/// The props of [`AnalogGauge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AnalogGaugeProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The reading; the needle stops at the ends of the scale.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The low end of the scale.
    #[prop(default)]
    pub min: Prop<f32>,
    /// The high end of the scale.
    #[prop(default = 100.0)]
    pub max: Prop<f32>,
    /// The unit after the reading, then the words at the low and the high end.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AnalogGaugeVariant>,
    /// The width of the face: 128, 192 or 256 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// How far the needle swings left and right of the top, in degrees.
const SWING: f32 = 70.0;

/// The parts of the scale between its long marks, and the short marks of each.
const PARTS: usize = 5;
const SHORT: usize = 2;

/// The needle's spring: heavy enough to swing past a new reading and come back.
const NEEDLE: Spring = Spring { damping: motion::GENTLE.damping * 0.7, ..motion::GENTLE };

/// The radius of the scale, as a share of the face's width.
const RADIUS: f32 = 0.4;

/// The side of the hub the needle turns on.
const HUB: Points = space::S3;

/// The width of the face at `size`.
fn width(size: Size) -> f32 {
    match size {
        Size::Small => space::S16.0 * 2.0,
        Size::Default => space::S16.0 * 3.0,
        Size::Large => space::S16.0 * 4.0,
    }
}

/// The type of the reading at `size`.
fn figure(size: Size) -> TypeStyle {
    match size {
        Size::Small => text::LABEL,
        Size::Default => text::H3,
        Size::Large => text::STAT,
    }
}

/// Where `value` stands in `min..=max`, 0 to 1.
fn share(value: f32, min: f32, max: f32) -> f32 {
    let [value, min, max] = [value, min, max].map(f64::from);
    if max > min { ((value - min) / (max - min)).max(0.0).min(1.0) as f32 } else { 0.0 }
}

/// A gauge; screen readers hear the label, the reading and the unit.
#[component]
pub fn AnalogGauge(props: AnalogGaugeProps) -> impl IntoElement {
    let filled = move || props.variant.get() == AnalogGaugeVariant::Filled;
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let angle = move || {
        (share(props.value.get(), props.min.get(), props.max.get()) * 2.0 - 1.0) * SWING
    };
    let needle = animated_value(untracked(angle));
    effect(move || spring(&needle, angle(), NEEDLE));
    let quiet = move || if filled() { color::primary_foreground().opacity(opacity::HOVER) } else { color::muted_foreground() };
    let tone = move || tones(filled()).0;
    let shown = move || number(props.value.get().into(), 1, "");
    let face = dynamic(move || {
        let size = props.size.get();
        let wide = width(size);
        let (mid, r) = (wide / 2.0, wide * RADIUS);
        let hub = r + space::S4.0;
        let down = hub - mid;
        let scale = canvas(move || {
            let p = Painter::new()
                .stroke_color(paint(tones(filled()).1))
                .line_width(space::S2.0)
                .begin_path()
                .arc(mid, hub, r - space::S1.0, radians(-SWING), radians(SWING))
                .stroke()
                .stroke_color(paint(quiet()))
                .line_width(stroke::BORDER.0);
            (0..=PARTS * SHORT).fold(p, |p, i| {
                let at = SWING * (2.0 * i as f32 / (PARTS * SHORT) as f32 - 1.0);
                let long = if i % SHORT == 0 { space::S2.0 } else { space::S1.0 };
                let ((x, y), (to_x, to_y)) = (spot(mid, r, at), spot(mid, r - long, at));
                p.begin_path().move_to(x, y + down).line_to(to_x, to_y + down).stroke()
            })
        });
        let arm = r - space::S1.0;
        let hand = view()
            .absolute()
            .left(px(mid) - stroke::LINE / 2.0)
            .top(px(hub - arm))
            .w(stroke::LINE)
            .h(px(arm * 2.0))
            .bind_transform(TransformKind::Rotate, &needle)
            .child(view().h(px(arm)).rounded(radius::FULL).bg(tone));
        let pivot = view()
            .absolute()
            .left(px(mid) - HUB / 2.0)
            .top(px(hub) - HUB / 2.0)
            .size(HUB)
            .rounded(radius::FULL)
            .border(stroke::RING)
            .border_color(tone)
            .bg(move || if filled() { color::primary() } else { color::card() })
            .shadow(shadow::SM);
        let end = move |i: usize, side: f32| {
            let (x, y) = spot(mid, r - space::S1.0, side * SWING);
            // As wide as reaches the face's edge on its side of the pivot.
            let half = x.min(wide - x);
            view().absolute().left(px(x - half)).w(px(half * 2.0)).top(px(y + down) + space::S3 + space::S0_5).h(space::S0).items_center().justify_center().child(
                named(move || word(i), move || typeset(text(move || word(i)).number_of_lines(1), text::CAPTION).max_w(relative(1.0)).tabular_nums().text_color(quiet)),
            )
        };
        let reading = view()
            .flex_row()
            .items_baseline()
            .justify_center()
            .gap(space::S1)
            .child(typeset(text(shown).number_of_lines(1), figure(size)).tabular_nums().flex_shrink_0())
            .child(named(move || word(0), move || typeset(text(move || word(0)).number_of_lines(1), text::CAPTION).flex_shrink(1.0).text_color(quiet)));
        let dial = view().h(px(hub) + HUB).child(scale.absolute().inset(space::S0)).child(end(1, -1.0)).child(end(2, 1.0)).child(hand).child(pivot);
        view().w(px(wide)).pb(space::S3).child(dial).child(reading)
    });
    let face = screen(filled)
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(move || SharedString::from(spoken([props.label.get(), shown(), word(0)])))
        .overflow_hidden()
        .child(face);
    // Hugs the gauge in a column without leaving the middle of a row.
    view().items_start().child(face)
}

#[cfg(test)]
mod tests {
    use super::share;

    #[test]
    fn the_middle_of_any_range_stands_in_the_middle() {
        for far in [1.0, 50.0, 3e38_f32] {
            assert_eq!(share(0.0, -far, far), 0.5, "{far}");
        }
    }
}
