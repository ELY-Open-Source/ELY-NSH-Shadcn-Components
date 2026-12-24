//! 0148 DescriptionList: terms and their details, a row for each on hairlines or a grid of cells.

use nsh_core::prelude::*;

use crate::{
    styled::{look::{choices, named, says}, stat_card::spoken, text::typeset},
    tokens::{color, space, stroke, text},
};

/// The look of a [`DescriptionList`]; `rows` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DescriptionListVariant {
    /// The details in a column beside their terms.
    #[default]
    Rows,
    /// Each detail under its term, as many side by side as fit.
    Cells,
}

/// The props of [`DescriptionList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DescriptionListProps {
    /// The heading above; screen readers name the list by it. Empty shows none.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The terms.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// The details, one per term.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DescriptionListVariant>,
}

/// The narrowest a cell gets.
const CELL: f32 = space::S16.0 * 2.25;

/// The share of a row its term takes.
const TERM: f32 = 1.0 / 3.0;

/// A list of pairs; screen readers hear each term with its detail.
#[component]
pub fn DescriptionList(props: DescriptionListProps) -> impl IntoElement {
    let cells = move || props.variant.get() == DescriptionListVariant::Cells;
    let terms = choices(props.terms);
    let pair = move |entry: ReadSignal<(usize, SharedString)>, place: ReadSignal<usize>| {
        let term = move || entry.get().1;
        let detail = move || props.details.with(|d| d.get(entry.get().0).cloned().unwrap_or_default());
        let last = move || place.get() + 1 == terms.with(Vec::len);
        view()
            .accessible(true)
            .label(move || spoken([term(), detail()]))
            .flex_row()
            .gap(space::S4)
            .py(space::S3)
            .border_b(move || if last() || cells() { space::S0 } else { stroke::BORDER })
            .border_color(color::border)
            .style_when(cells, |s| s.flex_col().gap(space::S1).py(space::S0))
            .child(typeset(text(term), text::BODY).w(move || if cells() { Length::Auto } else { Length::from(relative(TERM)) }).flex_shrink(0.0).text_color(color::muted_foreground))
            .child(named(detail, move || typeset(text(detail), text::BODY).flex_shrink(1.0).text_color(color::foreground)))
    };
    view()
        .w_full()
        .gap(move || if cells() { space::S4 } else { space::S1 })
        .child(dynamic(move || props.title.with(|t| says(t)).then(|| typeset(text(props.title), text::TITLE).role(AccessibilityRole::Header).text_color(color::foreground))))
        .child(
            view()
                .role(AccessibilityRole::List)
                .label(props.title)
                .style_when(cells, |s| s.grid().grid_template_columns(SharedString::from(format!("repeat(auto-fill, minmax({CELL}px, 1fr))"))).gap(space::S6))
                .child(each(terms, |t: &(usize, SharedString)| t.1.clone(), pair)),
        )
}
