//! 0156 StatCard: a figure under its name, its change in a badge, a line of its recent values and a note.

use nsh_core::{
    TransformKind,
    canvas::{LineCap, LineJoin},
    prelude::*,
};

use crate::{
    Size,
    motion::animate,
    styled::{
        data_table::TITLE,
        icon::{IconGlyph, icon},
        look::{card, named, says},
        text::typeset,
    },
    tokens::{color, motion, opacity, radius, size, space, stroke, text},
};

/// The look of a [`StatCard`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum StatCardVariant {
    /// The card surface.
    #[default]
    Default,
    /// Filled in the primary color, for the one figure that matters.
    Primary,
}

/// The props of [`StatCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatCardProps {
    /// What the figure is.
    pub label: Prop<SharedString>,
    /// The figure with its unit.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The change with its sign (`+4.2%`, `-0.8 s`), the arrow beside it follows the sign; empty shows none.
    #[prop(default)]
    pub delta: Prop<SharedString>,
    /// What screen readers hear for a rise; `{delta}` is the change.
    #[prop(default)]
    pub up: Prop<SharedString>,
    /// What screen readers hear for a fall; `{delta}` is the change.
    #[prop(default)]
    pub down: Prop<SharedString>,
    /// The note at the foot: what the change is measured against; empty shows none.
    #[prop(default)]
    pub period: Prop<SharedString>,
    /// Recent values, oldest first, drawn as a line; fewer than two draw none.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<StatCardVariant>,
}

/// The turn of the arrow for a fall, drawn pointing up and to the right.
const FALL: f32 = std::f32::consts::FRAC_PI_2;

/// The finite values of `trend` between its least, 0, and its greatest, 1.
fn levels(trend: &[f32]) -> Vec<f32> {
    let finite: Vec<f64> = trend.iter().filter(|v| v.is_finite()).map(|v| f64::from(*v)).collect();
    let (low, high) = finite.iter().fold((f64::MAX, f64::MIN), |(low, high), v| (low.min(*v), high.max(*v)));
    let span = if high > low { high - low } else { 1.0 };
    finite.iter().map(|v| ((v - low) / span) as f32).collect()
}

/// Whether a change with its sign is a fall.
fn falls(delta: &str) -> bool {
    delta.trim_start().starts_with(['-', '−', '–'])
}

/// `words` in one line for screen readers, the empty ones left out.
pub(crate) fn spoken<const N: usize>(words: [SharedString; N]) -> String {
    words.iter().map(|w| w.as_ref()).filter(|w: &&str| says(w)).collect::<Vec<_>>().join(" ")
}

/// Text that slides up into place each time `value` changes, but not as it is first shown.
pub(crate) fn changing(element: View, value: impl Fn() -> SharedString + 'static) -> View {
    let arrive = animated_value(1.0);
    let first = signal(true);
    effect(move || {
        value();
        if first.get_untracked() {
            first.set(false);
            return;
        }
        arrive.set(0.0);
        animate(&arrive, 1.0, motion::BASE, motion::OUT);
    });
    element.bind_opacity(&arrive).bind_transform(TransformKind::TranslateY, &arrive.interpolate(&[0.0, 1.0], &[space::S1.0, 0.0]))
}

/// The most of the head's width the change takes.
const DELTA: f32 = 0.5;

/// A card screen readers hear as one sentence: the name, the figure, the change and the note.
#[component]
pub fn StatCard(props: StatCardProps) -> impl IntoElement {
    let filled = move || props.variant.get() == StatCardVariant::Primary;
    let strong = move || if filled() { color::primary_foreground() } else { color::card_foreground() };
    let quiet = move || if filled() { color::primary_foreground() } else { color::muted_foreground() };
    let falling = move || props.delta.with(|d| falls(d));
    let said = move || {
        let change = props.delta.get();
        let phrase = if falling() { props.down.get() } else { props.up.get() };
        let moved = if says(&change) && says(&phrase) { phrase.replace("{delta}", &change).into() } else { change };
        spoken([props.label.get(), props.value.get(), moved, props.period.get()])
    };
    let badge = dynamic(move || {
        props.delta.with(|d| says(d)).then(|| {
            view()
                .flex_row()
                .items_center()
                .max_w(relative(DELTA))
                .gap(space::S1)
                .pl(space::S1_5)
                .pr(space::S2)
                .py(space::S0_5)
                .rounded(radius::FULL)
                .border(stroke::BORDER)
                .border_color(move || if filled() { color::primary_foreground().opacity(opacity::ERROR_RING) } else { color::border() })
                .text_color(strong)
                .child(view().rotate(move || Radians(if falling() { FALL } else { 0.0 })).child(icon().glyph(IconGlyph::ArrowUpRight).size(Size::Small)))
                .child(typeset(text(props.delta).number_of_lines(1), TITLE).flex_shrink(1.0).tabular_nums())
        })
    });
    let wide = signal(0.0_f32);
    let trend = computed(move || props.trend.with(|t| levels(t)));
    let line = canvas(move || {
        let points = trend.get();
        // Half the line's weight and its end stay inside the drawing.
        let (rim, w, h) = (stroke::LINE.0, wide.get(), size::CONTROL_LARGE.0);
        let p = Painter::new();
        if points.len() < 2 || w <= 0.0 {
            return p;
        }
        let at = |i: usize| (rim + (w - rim * 2.0) * i as f32 / (points.len() - 1) as f32, h - rim - points[i] * (h - rim * 2.0));
        let trace = |p: Painter| (1..points.len()).fold(p.begin_path().move_to(at(0).0, at(0).1), |p, i| p.line_to(at(i).0, at(i).1));
        let tone = if filled() { color::primary_foreground() } else { color::primary() };
        let under = trace(p).line_to(at(points.len() - 1).0, h).line_to(at(0).0, h).close_path();
        let p = under.fill_color(nsh_core::prelude::color(tone.opacity(opacity::TINT))).fill();
        trace(p).line_width(stroke::LINE.0).line_cap(LineCap::Round).line_join(LineJoin::Round).stroke_color(nsh_core::prelude::color(tone)).stroke()
    });
    card(view())
        .accessible(true)
        .label(said)
        .w_full()
        .gap(space::S1)
        .p(space::S6)
        .bg(move || if filled() { color::primary() } else { color::card() })
        .style_when(filled, |s| s.border_color(|| AdaptiveColor::TRANSPARENT))
        .child(view().flex_row().items_center().justify_between().gap(space::S2).min_h(space::S6).child(typeset(text(props.label).number_of_lines(1), text::BODY).flex_shrink(1.0).text_color(quiet)).child(badge))
        .child(changing(view(), move || props.value.get()).child(named(move || props.value.get(), move || typeset(text(props.value).number_of_lines(1), text::STAT).tabular_nums().text_color(strong))))
        .child(line.w_full().h(size::CONTROL_LARGE).mt(space::S3).on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0)).style_when(move || trend.with(|t| t.len() < 2), |s| s.hidden()))
        .child(dynamic(move || props.period.with(|p| says(p)).then(|| typeset(text(props.period), text::CAPTION).mt(space::S2).text_color(quiet))))
}

#[cfg(test)]
mod tests {
    use super::levels;

    #[test]
    fn every_level_stands_between_the_least_and_the_greatest() {
        let odd = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MIN, f32::MAX, -1.0, 0.0, 2.0];
        for a in odd {
            for b in odd {
                for c in odd {
                    let trend = [a, b, c];
                    let levels = levels(&trend);
                    assert_eq!(levels.len(), trend.iter().filter(|v| v.is_finite()).count());
                    assert!(levels.iter().all(|l| (0.0..=1.0).contains(l)), "{trend:?}: {levels:?}");
                }
            }
        }
        assert_eq!(levels(&[1.0, 3.0, 2.0]), [0.0, 1.0, 0.5]);
    }
}
