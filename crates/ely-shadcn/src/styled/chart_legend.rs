//! 0229 ChartLegend: series keys that switch their series off and on, a struck name for a hidden one (reference image 2 swatch keys, image 3 REC lamp).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::{touch_height, touch_min, touch_slop},
    motion::{animate, state_transition},
    styled::{line_chart::ink, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`ChartLegend`]; `row` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ChartLegendVariant {
    /// Keys in a wrapping row.
    #[default]
    Row,
    /// Keys stacked, ruled between.
    Column,
}

/// The props of [`ChartLegend`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartLegendProps {
    /// What screen readers call the legend.
    pub label: Prop<SharedString>,
    /// The series names.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// What screen readers hear after a hidden series' name.
    #[prop(default)]
    pub hidden: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ChartLegendVariant>,
}

/// What a [`ChartLegend`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChartLegendEvent {
    /// A key was pressed: the series and whether it shows now.
    #[args(index, shown)]
    Toggle(u32, bool),
}

/// A legend: a press or Space hides a series; its swatch empties to an outline and a rule strikes its name over `BASE`.
#[component]
pub fn ChartLegend(props: ChartLegendProps, cx: Scope<ChartLegendEvent>) -> impl IntoElement {
    let off = signal(Vec::<usize>::new());
    let keys = dynamic(move || {
        let column = props.variant.get() == ChartLegendVariant::Column;
        view().flex_row().flex_wrap().gap(if column { space::S0 } else { space::S2 }).children((0..props.items.with(Vec::len)).map(move |i| {
            let shown = move || off.with(|o| !o.contains(&i));
            let strike = animated_value(0.0);
            effect(move || animate(&strike, if shown() { 0.0 } else { 1.0 }, motion::BASE, motion::OUT));
            let name = move || props.items.with(|n| n.get(i).cloned().unwrap_or_default());
            let key = state_transition(nsh_base::toggle())
                .pressed(move || shown())
                .accessibility_label(move || Some(if shown() { name() } else { format!("{}, {}", name(), props.hidden.get()).into() }))
                .on_change(move |next: &bool| {
                    off.update(|o| if *next { o.retain(|x| *x != i) } else { o.push(i) });
                    cx.emit(ChartLegendEvent::Toggle(i as u32, *next));
                })
                .hit_slop(touch_slop(nsh_core::Size::new(space::S9, size::CONTROL_SMALL)))
                .min_w(touch_min())
                .justify_center()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .min_h(touch_height(size::CONTROL_SMALL))
                .px(space::S1)
                .rounded(radius::NONE)
                .focus_visible(|s| s.border_color(color::ring))
                .child(view().size(space::S3).rounded(radius::NONE).border(stroke::BORDER).border_color(move || ink(i)).bg(move || if shown() { ink(i) } else { AdaptiveColor::TRANSPARENT }))
                .child(
                    view()
                        .relative()
                        .justify_center()
                        .child(typeset(text(name), text::MICRO).uppercase().text_color(move || if shown() { color::foreground() } else { color::muted_foreground() }))
                        .child(view().absolute().left(space::S0).right(space::S0).h(stroke::HAIRLINE).bg(color::muted_foreground).origin_left().bind_transform(TransformKind::ScaleX, &strike)),
                );
            if column { key.w_full().border_b(stroke::HAIRLINE).border_color(color::border) } else { key.border(stroke::HAIRLINE).border_color(AdaptiveColor::TRANSPARENT).hover(|s| s.border_color(color::border)) }
        }))
    });
    view().role(AccessibilityRole::List).label(props.label).child(keys)
}
