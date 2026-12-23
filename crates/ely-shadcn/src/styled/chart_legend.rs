//! 0229 ChartLegend: the series of a chart by mark and name, each a toggle that hides its series and shows it again.

use nsh_base::ToggleElement;
use nsh_core::{PropertyValue, StyleKey, element::Style, prelude::*};

use crate::{
    adaptive::{touch_height, touch_min},
    styled::{
        button::{ButtonVariant, face},
        text::typeset,
    },
    tokens::{color, opacity, radius, size, space, stroke, text},
};

/// The look of a [`ChartLegend`]; `row` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ChartLegendVariant {
    /// The series side by side, wrapping, over or under a chart.
    #[default]
    Row,
    /// The series under each other, beside a chart.
    Column,
}

/// The props of [`ChartLegend`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartLegendProps {
    /// What screen readers call the legend.
    pub label: Prop<SharedString>,
    /// The series' names, in the order of the chart's `series`, which gives them their colors.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// What screen readers hear after the name of a hidden series.
    #[prop(default)]
    pub hidden: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ChartLegendVariant>,
}

/// What a [`ChartLegend`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChartLegendEvent {
    /// A series was hidden or shown: its index and whether it shows now; give the chart no values for a hidden one.
    #[args(index, shown)]
    Toggle(u32, bool),
}

/// The series colors of the theme; a series past the last takes a weaker step of the first ones.
const HUES: usize = 5;

/// How strong the series colors are the first, second and third time round.
const STEPS: [f32; 3] = [1.0, opacity::DISABLED, opacity::ERROR_RING];

/// The hue of series `i` and how strong it is.
fn hue(i: usize) -> (usize, f32) {
    (i % HUES, STEPS[(i / HUES).min(STEPS.len() - 1)])
}

/// The color of series `i`.
pub(crate) fn series_color(i: usize) -> AdaptiveColor {
    let (hue, strength) = hue(i);
    [color::chart_1, color::chart_2, color::chart_3, color::chart_4, color::chart_5][hue]().opacity(strength)
}

/// The class filling a mark with series `i`'s color at `share` of its strength.
pub(crate) fn series_class(i: usize, share: f32) -> SharedString {
    let (hue, strength) = hue(i);
    format!("fill-chart-{}/{}", hue + 1, (strength * share * 100.0).round()).into()
}

/// The dashes that tell the lines of the series apart without their colors; the first is solid.
const DASHES: [&[Points]; HUES] = [&[], &[space::S1_5, space::S1], &[space::S0_5, space::S1], &[space::S2, space::S1, space::S0_5, space::S1], &[space::S3, space::S1]];

/// The dashes of series `i`'s line.
pub(crate) fn dashes(i: usize) -> &'static [Points] {
    DASHES[i % HUES]
}

/// [`dashes`] as the style of a plot's line.
pub(crate) fn dashed(i: usize) -> Style {
    match dashes(i) {
        [] => Style::default(),
        dashes => Style::default().with(StyleKey::StrokeDasharray, PropertyValue::Dashes(Some(dashes.into()))),
    }
}

/// Whether the points of series `i` are rings rather than discs, which tells neighbors apart without their colors.
pub(crate) fn hollow(i: usize) -> bool {
    i % 2 == 1
}

/// How a chart draws its series, which the keys of its legend and tooltip repeat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    /// Bars, slices and tiles: a rounded square.
    Swatch,
    /// Lines: a short run of the line, dashed as it is.
    Trace,
    /// Points: a disc or a ring.
    Point,
    /// A period that rose: a pale square under a line in the color of gains.
    Rise,
    /// A period that fell: a square in the color of losses.
    Fall,
}

/// How strong the wash of a color is under its line or in its tile.
pub(crate) const WASH: f32 = opacity::TINT * 2.0;

/// The rounding of a swatch.
const CORNER: Points = space::S0_5;

/// Series `i` as a chart of `mark`s draws it, small enough to stand before its name.
pub(crate) fn key(i: usize, mark: Mark) -> View {
    let dot = view().size(space::S2).flex_shrink_0();
    match mark {
        Mark::Swatch => dot.rounded(CORNER).bg(move || series_color(i)),
        Mark::Point if hollow(i) => dot.rounded(radius::FULL).border(stroke::LINE).border_color(move || series_color(i)),
        Mark::Point => dot.rounded(radius::FULL).bg(move || series_color(i)),
        Mark::Rise => dot.border_t(stroke::LINE).border_color(color::success).bg(|| color::success().opacity(WASH)),
        Mark::Fall => dot.rounded(CORNER).bg(color::destructive),
        Mark::Trace => {
            let run = canvas(move || {
                let middle = stroke::LINE.0 / 2.0;
                Painter::new()
                    .stroke_color(nsh_core::prelude::color(series_color(i)))
                    .line_width(stroke::LINE.0)
                    .line_dash(dashes(i))
                    .begin_path()
                    .move_to(0.0, middle)
                    .line_to(space::S4.0, middle)
                    .stroke()
            });
            view().flex_shrink_0().child(run.w(space::S4).h(stroke::LINE))
        }
    }
}

/// A toggle called `name` that picks a part of a chart, shaded while `on`.
pub(crate) fn pick(name: impl Fn() -> SharedString + 'static, on: impl Fn() -> bool + Copy + 'static, report: impl Fn(bool) + 'static) -> ToggleElement {
    let toggle = nsh_base::toggle().pressed(on).accessibility_label(move || Some(name())).on_change(move |next: &bool| report(*next));
    face(toggle, || ButtonVariant::Ghost).flex_row().items_center().gap(space::S2).px(space::S2).style_when(on, |s| s.bg(color::accent).text_color(color::accent_foreground))
}

/// The name in a [`pick`], in medium type while `on`.
pub(crate) fn picked_name(name: impl Fn() -> SharedString + 'static, on: impl Fn() -> bool + Copy + 'static) -> Text {
    typeset(text(name).number_of_lines(1), text::BODY).style_when(on, |s| s.font_weight(FontWeight(text::LABEL.weight)))
}

/// Toggles by series: a hidden one keeps its place and color, its swatch empty and its name struck through.
#[component]
pub fn ChartLegend(props: ChartLegendProps, cx: Scope<ChartLegendEvent>) -> impl IntoElement {
    let hidden = signal(Vec::<usize>::new());
    let column = move || props.variant.get() == ChartLegendVariant::Column;
    let toggle = move |i: usize| {
        let shown = move || hidden.with(|h| !h.contains(&i));
        let name = move || props.items.with(|n| n.get(i).cloned().unwrap_or_default());
        let swatch = view()
            .size(space::S2)
            .flex_shrink_0()
            .rounded(CORNER)
            .border(stroke::BORDER)
            .border_color(move || series_color(i))
            .bg(move || if shown() { series_color(i) } else { AdaptiveColor::TRANSPARENT });
        let button = nsh_base::toggle()
            .pressed(shown)
            .accessibility_label(move || Some(if shown() { name() } else { format!("{}, {}", name(), props.hidden.get()).into() }))
            .on_change(move |next: &bool| {
                hidden.update(|h| if *next { h.retain(|at| *at != i) } else { h.push(i) });
                cx.emit(ChartLegendEvent::Toggle(i as u32, *next));
            });
        face(button, || ButtonVariant::Ghost)
            .flex_row()
            .items_center()
            .gap(space::S2)
            .min_w(touch_min())
            .max_w(relative(1.0))
            .h(touch_height(size::CONTROL_SMALL))
            .px(space::S2)
            .style_when(move || !shown(), |s| s.text_color(color::muted_foreground))
            .child(swatch)
            .child(typeset(text(name).number_of_lines(1), text::BODY).flex_shrink(1.0).style_when(move || !shown(), |s| s.line_through()))
    };
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .flex_row()
        .flex_wrap()
        .gap_x(space::S1)
        .style_when(column, |s| s.flex_col())
        .child(each(move || (0..props.items.with(Vec::len)).collect::<Vec<_>>(), |i| *i, move |i, _| toggle(i.get_untracked())))
}
