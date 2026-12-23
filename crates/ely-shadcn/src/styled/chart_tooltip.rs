//! 0230 ChartTooltip: the card a chart shows for the row under the pointer, its name over each series' value.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    motion::animate,
    styled::{
        chart_legend::{Mark, key},
        line_chart::{figure, places},
        look::appear,
        text::typeset,
    },
    tokens::{TypeStyle, color, motion, radius, shadow, space, stroke, text},
};

/// The look of a [`ChartTooltip`]; `dot` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ChartTooltipVariant {
    /// A swatch before each series, for bars, slices and tiles.
    #[default]
    Dot,
    /// A short run of each series' line, dashed as `LineChart` draws it.
    Line,
}

/// The props of [`ChartTooltip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartTooltipProps {
    /// The heading: the row it reads, such as a time or a category.
    pub title: Prop<SharedString>,
    /// The series' names, in the order of the chart's `series`, which gives them their colors.
    #[prop(default)]
    pub rows: Prop<Vec<SharedString>>,
    /// Each series' value, in the same order; a missing one shows a dash.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// The unit after each value.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ChartTooltipVariant>,
}

/// A line of a chart's legend or tooltip: a series by its mark, its name and what it reads.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Entry {
    /// The series and how the chart draws it; none leaves the mark out.
    pub(crate) mark: Option<(usize, Mark)>,
    /// The series' name.
    pub(crate) name: SharedString,
    /// Its value in words; empty shows none.
    pub(crate) value: SharedString,
}

impl Entry {
    /// It in words, for screen readers.
    pub(crate) fn spoken(&self) -> SharedString {
        [&self.name, &self.value].into_iter().filter(|w| !w.is_empty()).map(ToString::to_string).collect::<Vec<_>>().join(" ").into()
    }
}

/// Captions in the weight of labels: headings and values among captions.
pub(crate) const STRONG: TypeStyle = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };

/// The least and the most a tooltip is wide.
const WIDTH: (Points, Points) = (Points(space::S16.0 * 2.0), Points(space::S16.0 * 4.0));

/// What a chart reads out of a row: the row's name over a line per series.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Reading {
    /// The row's name; empty shows none.
    pub(crate) title: SharedString,
    /// The series, each with its value in the row.
    pub(crate) entries: Vec<Entry>,
}

impl Reading {
    /// It in words, for screen readers.
    pub(crate) fn spoken(&self) -> SharedString {
        std::iter::once(self.title.clone()).filter(|t| !t.is_empty()).chain(self.entries.iter().map(Entry::spoken)).map(|w| w.to_string()).collect::<Vec<_>>().join(", ").into()
    }
}

/// The card of a tooltip; it keeps what it read last while it fades away.
pub(crate) fn card(reading: impl Fn() -> Option<Reading> + 'static) -> View {
    let last = stored(Reading::default());
    let held = computed(move || {
        if let Some(reading) = reading() {
            last.replace(reading);
        }
        last.get()
    });
    let title = move || held.with(|r| r.title.clone());
    let line = move |i: usize| {
        let mark = computed(move || held.with(|r| r.entries.get(i).and_then(|e| e.mark)));
        let words = move |of: fn(&Entry) -> &SharedString| text(move || held.with(|r| r.entries.get(i).map(|e| of(e).clone()).unwrap_or_default())).number_of_lines(1);
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .child(dynamic(move || mark.get().map(|(series, mark)| key(series, mark))))
            .child(when(move || held.with(|r| r.entries.get(i).is_some_and(|e| !e.name.is_empty())), move || typeset(words(|e| &e.name), text::CAPTION).flex_1().text_color(color::muted_foreground)))
            .child(typeset(words(|e| &e.value), STRONG).flex_shrink_0().tabular_nums())
    };
    view()
        .min_w(WIDTH.0)
        .max_w(WIDTH.1)
        .gap(space::S1_5)
        .px(space::S2_5)
        .py(space::S1_5)
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(color::popover)
        .text_color(color::popover_foreground)
        .shadow(shadow::MD)
        .child(when(move || !title().is_empty(), move || typeset(text(title).number_of_lines(1), STRONG)))
        .child(each(move || (0..held.with(|r| r.entries.len())).collect::<Vec<_>>(), |i| *i, move |i, _| line(i.get_untracked())))
}

/// Where a card of `card` points goes along a side of `room` points to stand `space::S3` from `at`, towards the middle and inside.
fn beside(at: f32, card: f32, room: f32) -> f32 {
    let gap = space::S3.0;
    let start = if at > room / 2.0 { at - gap - card } else { at + gap };
    start.clamp(0.0, (room - card).max(0.0))
}

/// A layer over a chart that shows `content` beside the point `at` names, fading as it comes and goes; it takes no pointer.
pub(crate) fn float(at: impl Fn() -> Option<Point<Points>> + 'static, content: View) -> View {
    let (room, card) = (signal(Size::<Points>::default()), signal(Size::<Points>::default()));
    let (x, y, shown) = (animated_value(0.0), animated_value(0.0), animated_value(0.0));
    effect(move || {
        let Some(at) = at() else {
            animate(&shown, 0.0, motion::FAST, motion::IN);
            return;
        };
        let (room, card) = (room.get(), card.get());
        x.set(beside(at.x.0, card.width.0, room.width.0));
        y.set((at.y.0 - card.height.0 / 2.0).clamp(0.0, (room.height.0 - card.height.0).max(0.0)));
        animate(&shown, 1.0, motion::FAST, motion::OUT);
    });
    view()
        .absolute()
        .inset(space::S0)
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .on_layout(move |b: &Bounds<Points>| room.set(b.size))
        .child(
            view()
                .absolute()
                .top(space::S0)
                .left(space::S0)
                .on_layout(move |b: &Bounds<Points>| card.set(b.size))
                .bind_opacity(&shown)
                .bind_transform(TransformKind::TranslateX, &x)
                .bind_transform(TransformKind::TranslateY, &y)
                .child(content),
        )
}

/// A card that grows in once as it is made; its values change in place.
#[component]
pub fn ChartTooltip(props: ChartTooltipProps) -> impl IntoElement {
    let reading = move || {
        let mark = if props.variant.get() == ChartTooltipVariant::Line { Mark::Trace } else { Mark::Swatch };
        let (values, unit) = (props.values.get(), props.unit.get());
        let digits = places(values.iter().copied());
        let value = |i: usize| figure(values.get(i).copied().unwrap_or(f64::NAN), digits, &unit);
        let entry = |(i, name): (usize, &SharedString)| Entry { mark: Some((i, mark)), name: name.clone(), value: value(i) };
        Some(Reading { title: props.title.get(), entries: props.rows.with(|rows| rows.iter().enumerate().map(entry).collect()) })
    };
    appear(view()).role(AccessibilityRole::Summary).label(props.title).self_start().child(card(reading))
}
