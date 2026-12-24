//! 0178 Spotlight: one search over every kind of thing in the app, narrowed by kind, the highlighted result shown beside the list.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_height,
    styled::{
        command_palette::{id_of, list_height, place_of, rule, search_bar, search_entry, search_mark},
        look::{self, heading, named, row, row_states, says, told},
        nav_bar::{fits, strut},
        text::typeset,
        toggle_button::{ToggleButtonVariant, toggle_button},
    },
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`Spotlight`]; `preview` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SpotlightVariant {
    /// The names beside a pane with the highlighted result and its detail; the pane moves below where there is little room.
    #[default]
    Preview,
    /// The names, each with its detail under it.
    List,
}

/// The props of [`Spotlight`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpotlightProps {
    /// What screen readers call the search and its field.
    pub label: Prop<SharedString>,
    /// The hint in the search field.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The kinds of results: a button for each that shows only those, and the headings over them.
    #[prop(default)]
    pub categories: Prop<Vec<SharedString>>,
    /// The results of each kind.
    #[prop(default)]
    pub results: Prop<Vec<Vec<SharedString>>>,
    /// The detail of each result, in the shape of `results`.
    #[prop(default)]
    pub details: Prop<Vec<Vec<SharedString>>>,
    /// A line about the keys under the results, not shown on touch screens; empty shows none.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// Shown when nothing matches; `{query}` is what was typed.
    #[prop(default)]
    pub empty: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SpotlightVariant>,
}

/// What a [`Spotlight`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SpotlightEvent {
    /// A result was opened: its category and its index in the category.
    #[args(category, result)]
    Open(u32, u32),
    /// Escape was pressed in an empty search.
    Close,
}

/// The rows that show before the results scroll, with their details and without.
const ROWS: (f32, f32) = (6.5, 4.5);

/// Under this width the pane stands below the results.
const FOLD: f32 = space::S16.0 * 8.0;

/// Typing narrows the results, the arrow keys and the pointer move the highlight, Return opens it; Escape clears the search, then asks to close.
#[component]
pub fn Spotlight(props: SpotlightProps, cx: Scope<SpotlightEvent>) -> impl IntoElement {
    let list = move || props.variant.get() == SpotlightVariant::List;
    let (query, only, highlighted, wide) = (signal(SharedString::default()), signal(None::<usize>), signal(None::<(usize, usize)>), signal(f32::MAX));
    let pick = move |from: Prop<Vec<Vec<SharedString>>>, (c, i): (usize, usize)| from.with(|r| r.get(c).and_then(|row| row.get(i)).cloned().unwrap_or_default());
    let named_kinds = told(props.categories);
    let chosen = computed(move || only.get().filter(|c| named_kinds.with(|k| k.contains(c))));
    // A kind that lost its button narrows nothing, nor when its name comes back.
    effect(move || {
        if only.get().is_some_and(|c| !named_kinds.with(|k| k.contains(&c))) {
            only.set(None);
        }
    });
    let kind = move |c: usize| props.categories.with(|t| t.get(c).cloned().unwrap_or_default());
    let items = computed(move || {
        let item = move |c: usize, i: usize, name: &SharedString| {
            let item = nsh_base::CommandItem::new(id_of(c, i), name.clone());
            if says(&kind(c)) { item.group(kind(c)) } else { item }
        };
        props.results.with(|r| {
            let shown = r.iter().enumerate().filter(|(c, _)| chosen.get().is_none_or(|o| o == *c));
            shown.flat_map(|(c, row)| row.iter().enumerate().filter(|(_, name)| says(name)).map(move |(i, name)| item(c, i, name))).collect::<Vec<_>>()
        })
    });
    let none = computed(move || {
        let wanted = query.get().trim().to_lowercase();
        items.with(|items| !items.iter().any(|item| item.label.to_lowercase().contains(&wanted)))
    });
    let roomy = computed(move || fits(FOLD, wide));
    let split = computed(move || !list() && !none.get() && roomy.get());
    let kinds = move || {
        let toggle = move |index: ReadSignal<usize>, _: ReadSignal<usize>| {
            let c = index.get_untracked();
            toggle_button()
                .label(move || kind(c))
                .pressed(move || chosen.get() == Some(c))
                .variant(ToggleButtonVariant::Outline)
                .size(Size::Small)
                .on_change(move |on: &bool| only.set(on.then_some(c)))
        };
        scroll().horizontal().max_w(relative(1.0)).child(view().flex_row().gap(space::S1).py(space::S1_5).child(each(move || named_kinds.get(), |c: &usize| *c, toggle)))
    };
    let pane = move || {
        let shown = move || highlighted.get().filter(|at| !list() && !none.get() && says(&pick(props.results, *at)));
        dynamic(move || {
            shown().map(|at| {
                view()
                    .gap(space::S1)
                    .p(space::S4)
                    .border_color(color::border)
                    .style_with(move |s| if split.get() { s.border_l(stroke::BORDER) } else { s.border_t(stroke::BORDER) })
                    .child(named(move || kind(at.0), move || typeset(text(move || kind(at.0)), text::CAPTION).text_color(color::muted_foreground)))
                    .child(typeset(text(move || pick(props.results, at)), text::TITLE))
                    .child(named(move || pick(props.details, at), move || typeset(text(move || pick(props.details, at)), text::BODY).text_color(color::muted_foreground)))
            })
        })
    };
    let search = nsh_base::command()
        .items(items)
        .placeholder(move || Some(props.placeholder.get()))
        .accessibility_label(move || Some(props.label.get()))
        .on_query_change(move |q: &SharedString| query.set(q.clone()))
        .on_highlight_change(move |id: &Option<SharedString>| highlighted.set(id.as_deref().and_then(place_of)))
        .on_select(move |id: &SharedString| {
            if let Some((c, i)) = place_of(id) {
                cx.emit(SpotlightEvent::Open(c as u32, i as u32));
            }
        })
        .on_cancel(move || cx.emit(SpotlightEvent::Close))
        .search_prefix(search_mark())
        .search_suffix(view().max_w(relative(1.0)).child(dynamic(move || (!named_kinds.with(Vec::is_empty)).then(kinds))))
        .search_bar_style(move |s| search_bar(s).col_span_full().style_when(move || !roomy.get(), |s| s.flex_wrap().gap_y(space::S0)))
        .search_style(move |s| search_entry(s).style_when(move || !roomy.get(), |s| s.basis(relative(0.8))))
        .list_style(move |s| s.p(space::S1).max_h(move || list_height(if list() { ROWS.0 } else { ROWS.1 })).style_when(move || split.get(), |s| s.h(list_height(ROWS.1))).style_when(move || none.get(), |s| s.hidden()))
        .item_class(Some(row_states()))
        .item_style(move |s| row(s, Size::Default).style_when(list, |s| s.h(auto()).min_h(touch_height(size::CONTROL_SMALL)).py(space::S1_5)))
        .group_style(heading)
        .separator_style(rule)
        .render_item(move |e: &nsh_base::CommandEntry| {
            let at = place_of(&e.id).unwrap_or_default();
            view()
                .gap(space::S0_5)
                .child(text(e.label.clone()).number_of_lines(1))
                .child(dynamic(move || (list() && says(&pick(props.details, at))).then(|| typeset(text(move || pick(props.details, at)).number_of_lines(1), text::CAPTION).text_color(color::muted_foreground))))
        })
        .empty(named(move || props.empty.get(), move || {
            typeset(text(move || props.empty.with(|e| SharedString::from(e.replace("{query}", query.get().trim())))), text::BODY)
                .col_span_full()
                .px(space::S4)
                .py(space::S8)
                .text_center()
                .text_color(color::muted_foreground)
        }))
        .footer(pane())
        .grid()
        .grid_template_columns(move || SharedString::from(if split.get() { "minmax(0, 1fr) minmax(0, 1fr)" } else { "minmax(0, 1fr)" }));
    let hint = dynamic(move || {
        (is_desktop() && props.hint.with(|h| says(h))).then(|| {
            view()
                .min_h(size::CONTROL)
                .justify_center()
                .px(space::S3)
                .border_t(stroke::BORDER)
                .border_color(color::border)
                .child(typeset(text(props.hint).number_of_lines(1), text::CAPTION).text_color(color::muted_foreground))
        })
    });
    view()
        .role(AccessibilityRole::Search)
        .label(props.label)
        .w_full()
        .flex_shrink(1.0)
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(strut(|| FOLD))
        .child(look::card(view()).rounded(radius::LG).bg(color::popover).overflow_hidden().child(search).child(hint))
}
