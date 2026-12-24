//! 0157 KpiStrip: named figures in one bordered row that folds where they do not fit, each lit for a moment when it changes.

use nsh_core::prelude::*;

use crate::{
    motion::animate,
    styled::{
        look::{choices, named},
        stat_card::{changing, spoken},
        text::{measure, typeset},
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`KpiStrip`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KpiStripVariant {
    /// A bordered row on the card surface.
    #[default]
    Default,
    /// A quiet fill with no border, for a row inside another surface.
    Muted,
}

/// The props of [`KpiStrip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KpiStripProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The names of the figures.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The figures with their units, one per name.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<KpiStripVariant>,
}

/// The room on either side of a figure.
const PAD: Points = space::S4;

/// The narrowest a cell gets.
const CELL: f32 = space::S16.0 * 2.0;

/// Equal cells, as many to a row as the longest figure lets, hairlines between them.
#[component]
pub fn KpiStrip(props: KpiStripProps) -> impl IntoElement {
    let muted = move || props.variant.get() == KpiStripVariant::Muted;
    let wide = signal(0.0_f32);
    let need = computed(move || {
        let widest = |list: Prop<Vec<SharedString>>, style| list.with(|l| l.iter().map(|w| measure(w, style)).fold(0.0, f32::max));
        CELL.max(widest(props.values, text::STAT).max(widest(props.items, text::BODY)) + PAD.0 * 2.0 + stroke::BORDER.0).ceil()
    });
    let items = choices(props.items);
    let count = computed(move || items.with(Vec::len));
    // The cells of a row: as many as fit, fewer where that evens out the rows.
    let across = computed(move || {
        let n = count.get().max(1);
        let fit = ((wide.get() / need.get()) as usize).clamp(1, n);
        n.div_ceil(n.div_ceil(fit))
    });
    let cell = move |item: ReadSignal<(usize, SharedString)>, index: ReadSignal<usize>| {
        let name = move || item.get().1;
        let figure = move || props.values.with(|v| v.get(item.get().0).cloned().unwrap_or_default());
        let glow = animated_value(0.0);
        let first = signal(true);
        effect(move || {
            figure();
            if first.get_untracked() {
                first.set(false);
                return;
            }
            glow.set(1.0);
            animate(&glow, 0.0, motion::EMPHASIS, motion::OUT);
        });
        let (column, row) = (move || index.get() % across.get(), move || index.get() / across.get());
        let last = move || row() + 1 == count.get().div_ceil(across.get());
        view()
            .accessible(true)
            .label(move || spoken([name(), figure()]))
            .relative()
            .w(move || Length::from(px(wide.get() / across.get() as f32)))
            .gap(space::S1)
            .p(PAD)
            .border_r(move || if column() + 1 == across.get() { space::S0 } else { stroke::BORDER })
            .border_b(move || if last() { space::S0 } else { stroke::BORDER })
            .border_color(color::border)
            .child(view().absolute().inset(space::S0).bg(color::accent).bind_opacity(&glow))
            .child(typeset(text(name).number_of_lines(1), text::BODY).text_color(color::muted_foreground))
            .child(changing(view(), figure).child(named(figure, move || typeset(text(figure).number_of_lines(1), text::STAT).tabular_nums().text_color(color::foreground))))
    };
    view()
        .role(AccessibilityRole::List)
        .label(props.label)
        .w_full()
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(move || if muted() { AdaptiveColor::TRANSPARENT } else { color::border() })
        .bg(move || if muted() { color::muted() } else { color::card() })
        .overflow_hidden()
        .child(view().flex_row().flex_wrap().on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0)).child(each(items, |i: &(usize, SharedString)| i.1.clone(), cell)))
}
