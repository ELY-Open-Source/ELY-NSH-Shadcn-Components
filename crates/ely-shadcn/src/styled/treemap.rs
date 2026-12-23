//! 0225 Treemap: shares as tiles cut by card-colored gaps, each tagged with its name where the name fits whole and its value (reference image 9 db grid, image 2 KEYCAP tags).

use nsh_base::plot::{AppearKey, RowClass, TreemapPadding, TreemapValueLabel};
use nsh_core::{
    element::{RowAccessor, RowText, StyleRefinement},
    prelude::*,
};

use crate::{
    adaptive::{touch_height, touch_min, touch_slop},
    motion::state_transition,
    styled::{
        line_chart::{HEIGHT, chart_header, fill_class, ink, plot_motion, reading, rows},
        text::{measure, typeset},
    },
    tokens::{TypeStyle, color, radius, size, space, stroke, text},
};

/// The look of a [`Treemap`]; `tiles` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TreemapVariant {
    /// Tiles in the chart colors.
    #[default]
    Tiles,
    /// Card tiles framed in ink.
    Outline,
}

/// The props of [`Treemap`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TreemapProps {
    /// The caption; screen readers name the chart by it.
    pub label: Prop<SharedString>,
    /// The tile names.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// Each tile's value.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// The unit after each value.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TreemapVariant>,
}

/// What a [`Treemap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TreemapEvent {
    /// Another tile is under the pointer or picked; `null` when none.
    #[args(index)]
    Hover(Option<u32>),
}

/// A treemap: tiles open out one after another, the largest first; the pointer or a chip below picks one and the readout gives its value and share.
#[component]
pub fn Treemap(props: TreemapProps, cx: Scope<TreemapEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let report = move |row: Option<u32>| {
        hovered.set(row);
        cx.emit(TreemapEvent::Hover(row));
    };
    let name = move |i: usize| props.items.with(|n| n.get(i).cloned().unwrap_or_default());
    let value = move |i: usize| props.values.with(|v| v.get(i).copied().unwrap_or(f64::NAN));
    let sum = computed(move || props.values.with(|v| v.iter().sum::<f64>()).max(f64::EPSILON));
    let wide = signal(0.0_f32);
    let named = move |i: usize| {
        let n = name(i);
        let room = (value(i) / sum.get()) as f32 * wide.get();
        if room >= measure(&n, text::LABEL) + space::S2.0 * 2.0 { n } else { SharedString::default() }
    };
    let readout = dynamic(move || {
        view().flex_row().items_center().gap(space::S2).children(hovered.get().map(|i| {
            let i = i as usize;
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(view().size(space::S2).rounded(radius::NONE).bg(move || ink(i)))
                .child(typeset(text(name(i)), text::MICRO).uppercase().text_color(color::muted_foreground))
                .child(typeset(text(format!("{} · {:.1}%", reading(value(i), &props.unit.get()), value(i) / sum.get() * 100.0)), text::LABEL).text_color(color::foreground))
        }))
    });
    let map = dynamic(move || {
        let outline = props.variant.get() == TreemapVariant::Outline;
        let tag = |t: TypeStyle| move |s: StyleRefinement| s.font_family(t.font).font_weight(FontWeight(t.weight)).text_size(t.size).uppercase().bg(color::card).px(space::S1).text_color(color::foreground);
        let shapes = nsh_base::plot::treemap()
            .id(RowText::from_fn(|i| format!("t{i}").into()))
            .parent(RowText::from_fn(|_| SharedString::default()))
            .value(RowAccessor::key("s0"))
            .padding_inner(TreemapPadding::from(stroke::BORDER))
            .label(RowText::from_fn(named))
            .value_label(TreemapValueLabel::from_fn(move |_, v| format!("{v:.0}").into()))
            .label_style(tag(text::LABEL))
            .value_label_style(tag(text::MICRO))
            .stagger(Percentage(0.5))
            .inactive_opacity(Some(Percentage(0.4)))
            .hover_style(|s| s.border(stroke::BORDER).border_color(color::accent));
        let tiles = if outline {
            shapes.leaf_style(|s| s.fill_color(color::card).stroke_color(color::foreground).stroke_width(stroke::HAIRLINE))
        } else {
            shapes.leaf_class(Some(RowClass::from_fn(fill_class)))
        };
        nsh_base::plot::plot()
            .data(move || props.values.with(|v| rows(&[v.clone()])))
            .accessibility_label(move || Some(props.label.get()))
            .motion(plot_motion())
            .appear_generation(Some(AppearKey::from(0u32)))
            .w_full()
            .h(touch_height(HEIGHT))
            .on_layout(move |frame: &Bounds<Points>| if wide.get_untracked() != frame.size.width.0 { wide.set(frame.size.width.0) })
            .on_hover_change(move |index: &Option<u32>| report(*index))
            .child(tiles)
    });
    let chips = dynamic(move || {
        view().flex_row().flex_wrap().gap(space::S1).children((0..props.values.with(Vec::len)).map(|i| {
            let on = move || hovered.get() == Some(i as u32);
            state_transition(nsh_base::toggle())
                .pressed(move || on())
                .accessibility_label(move || Some(name(i)))
                .on_change(move |next: &bool| report(next.then_some(i as u32)))
                .hit_slop(touch_slop(nsh_core::Size::new(space::S9, size::CONTROL_SMALL)))
                .min_w(touch_min())
                .justify_center()
                .flex_row()
                .items_center()
                .gap(space::S1)
                .h(size::CONTROL_SMALL)
                .px(space::S2)
                .rounded(radius::NONE)
                .border(stroke::HAIRLINE)
                .border_color(move || if on() { color::accent() } else { color::border() })
                .child(view().size(space::S2).rounded(radius::NONE).bg(move || ink(i)))
                .child(typeset(text(move || name(i)), text::MICRO).uppercase().text_color(color::foreground))
        }))
    });
    view()
        .gap(space::S2)
        .flex_shrink(1.0)
        .min_h(auto())
        .max_w(relative(1.0))
        .child(chart_header(props.label, readout))
        .child(map)
        .child(chips)
}
