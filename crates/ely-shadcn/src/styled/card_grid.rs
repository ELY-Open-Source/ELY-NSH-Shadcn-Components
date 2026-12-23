//! 0154 CardGrid: selectable cards in as many equal columns as fit (reference image 2 module faceplates, image 1 frame corners).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`CardGrid`]; `grid` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CardGridVariant {
    /// Equal cards in rows, titles on one line.
    #[default]
    Grid,
    /// Alias 0155 Masonry: cards as tall as their text, packed into the shortest column.
    Masonry,
}

/// The props of [`CardGrid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardGridProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The card titles.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// A line under each title; fewer than `titles` leaves the rest without one.
    #[prop(default)]
    pub meta: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CardGridVariant>,
}

/// What a [`CardGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CardGridEvent {
    /// A card was pressed: its index.
    Select(u32),
}

/// The narrowest a column gets.
const COLUMN: f32 = space::S9.0 * 2.5;
/// Characters of body type per line of a card, for packing.
const PER_LINE: f32 = 24.0;

/// The cards of each column: in order for a grid, shortest column first for masonry.
fn pack(texts: &[SharedString], columns: usize, masonry: bool) -> Vec<Vec<usize>> {
    let mut out = vec![Vec::new(); columns.max(1)];
    let mut heights = vec![0.0_f32; columns.max(1)];
    for (i, t) in texts.iter().enumerate() {
        let at = if masonry { heights.iter().enumerate().min_by(|a, b| a.1.total_cmp(b.1)).map_or(0, |(c, _)| c) } else { i % out.len() };
        heights[at] += 2.0 + (t.chars().count() as f32 / PER_LINE).ceil();
        out[at].push(i);
    }
    out
}

/// Cards in columns: a pressed card fills ink, its corner bracket draws in vermilion.
#[component]
pub fn CardGrid(props: CardGridProps, cx: Scope<CardGridEvent>) -> impl IntoElement {
    let wide = signal(0.0_f32);
    let selected = signal(None::<usize>);
    let masonry = move || props.variant.get() == CardGridVariant::Masonry;
    let columns = move || ((wide.get() + space::S2.0) / (COLUMN + space::S2.0)).floor().max(1.0) as usize;
    let card = move |i: usize| {
        let on = move || selected.get() == Some(i);
        let corner = animated_value(0.0);
        effect(move || animate(&corner, if on() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
        let title = move || props.titles.with(|t| t.get(i).cloned().unwrap_or_default());
        let meta = move || props.meta.with(|m| m.get(i).cloned().unwrap_or_default());
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(format!("{} {}", title(), meta()).trim_end().to_string().into()))
            .on_press(move || {
                selected.set(Some(i));
                cx.emit(CardGridEvent::Select(i as u32));
            })
            .relative()
            .gap(space::S2)
            .p(space::S3)
            .min_h(touch_height(size::CONTROL))
            .rounded(radius::MICRO)
            .border(stroke::BORDER)
            .border_color(color::foreground)
            .bg(move || if on() { color::foreground() } else { color::card() })
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.border_color(color::ring))
            .child(
                view()
                    .absolute()
                    .top(space::S0)
                    .right(space::S0)
                    .size(space::S4)
                    .border_t(stroke::BORDER)
                    .border_r(stroke::BORDER)
                    .border_color(color::accent)
                    .origin_top_right()
                    .bind_transform(TransformKind::Scale, &corner),
            )
            .child(typeset(text(move || format!("{:02}", i + 1)), text::MICRO).text_color(move || if on() { color::background() } else { color::muted_foreground() }))
            .child(
                typeset(text(title), text::LABEL)
                    .uppercase()
                    .text_color(move || if on() { color::background() } else { color::foreground() })
                    .style_when(move || !masonry(), |s| s.number_of_lines(1)),
            )
            .child(typeset(text(meta), text::BODY).text_color(move || if on() { color::background() } else { color::muted_foreground() }).style_when(move || meta().is_empty(), |s| s.hidden()))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::List)
        .label(props.label)
        .w_full()
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(dynamic(move || {
            let lanes = props.titles.with(|t| pack(t, columns(), masonry()));
            view().flex_row().items_start().gap(space::S2).children(lanes.into_iter().map(move |lane| view().flex_1().basis(space::S0).min_w(space::S0).gap(space::S2).children(lane.into_iter().map(card))))
        }))
}
