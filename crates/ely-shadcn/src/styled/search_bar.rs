//! 0131 SearchBar: a search field with its button, tabs for where to search and the searches before.

use nsh_core::{FadingEdge, prelude::*};

use crate::{
    ButtonVariant, Size, TabVariant, button, search_field, tab,
    adaptive::touch_height,
    motion::animate,
    styled::{icon::IconGlyph, look, text::typeset},
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of a [`SearchBar`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SearchBarVariant {
    /// On the page.
    #[default]
    Default,
    /// In a card.
    Card,
}

/// The props of [`SearchBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SearchBarProps {
    /// Shown in the empty field; screen readers name the field by it.
    pub placeholder: Prop<SharedString>,
    /// Where to search, as tabs under the field; empty shows none.
    #[prop(default)]
    pub scopes: Prop<Vec<SharedString>>,
    /// What screen readers call the tabs.
    pub scope_label: Prop<SharedString>,
    /// The search button's label.
    pub submit: Prop<SharedString>,
    /// The heading over the searches before.
    #[prop(default)]
    pub recent_heading: Prop<SharedString>,
    /// The searches before, newest first, shown while the field is empty; an empty list shows nothing.
    #[prop(default)]
    pub recent: Prop<Vec<SharedString>>,
    /// What screen readers say for the button that empties the field.
    pub clear: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SearchBarVariant>,
}

/// What a [`SearchBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SearchBarEvent {
    /// Return, the button or a search before was pressed: the index of the scope and the query.
    #[args(scope, query)]
    Search(u32, String),
}

/// A search before is run again by a press; they fade in when the field empties.
#[component]
pub fn SearchBar(props: SearchBarProps, cx: Scope<SearchBarEvent>) -> impl IntoElement {
    let (picked, query) = (signal(0_u32), signal(String::new()));
    let scope = move || picked.get().min(props.scopes.with(Vec::len).saturating_sub(1) as u32);
    let search = move || cx.emit(SearchBarEvent::Search(untracked(scope), query.get_untracked()));
    let idle = move || query.with(String::is_empty) && !props.recent.with(Vec::is_empty);
    let fade = animated_value(if untracked(idle) { 1.0 } else { 0.0 });
    effect(move || if idle() { animate(&fade, 1.0, motion::BASE, motion::OUT) } else { fade.set(0.0) });
    let field = search_field()
        .label(props.placeholder)
        .placeholder(props.placeholder)
        .value(Prop::bind(move || SharedString::from(query.get())))
        .clear(props.clear)
        .on_change(move |t: &String| query.set(t.clone()))
        .on_submit(move |_: &String| search())
        .on_clear(move || query.set(String::new()));
    let scope_tab = move |name: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        tab()
            .label(name)
            .selected(Prop::bind(move || scope() == index.get() as u32))
            .variant(TabVariant::Line)
            .on_press(move || picked.set(index.get_untracked() as u32))
    };
    // The strip lies over the rule under it, so that the line of the chosen tab covers the rule.
    let scopes = when(move || !props.scopes.with(Vec::is_empty), move || {
        view().border_b(stroke::BORDER).border_color(color::border).child(
            scroll()
                .horizontal()
                .fading_edge_length(|| FadingEdge::both(space::S6))
                .mb(-stroke::BORDER)
                .child(nsh_base::tabs().accessibility_label(move || Some(props.scope_label.get())).flex_row().gap(space::S1).pb(stroke::BORDER).child(each(props.scopes, SharedString::clone, scope_tab))),
        )
    });
    let past = move |words: ReadSignal<SharedString>, _: ReadSignal<usize>| {
        button().label(words).icon(Some(IconGlyph::Clock)).variant(ButtonVariant::Secondary).size(Size::Small).on_press(move || {
            query.set(words.get_untracked().to_string());
            search();
        })
    };
    let card = move || props.variant.get() == SearchBarVariant::Card;
    look::card(view())
        .w_full()
        .gap(space::S4)
        .p(space::S4)
        .style_when(move || !card(), |s| s.p(space::S0).border(space::S0).bg(AdaptiveColor::TRANSPARENT).shadow_none())
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(view().flex_1().min_w(space::S0).child(field))
                .child(button().label(props.submit).h(|| touch_height(size::CONTROL)).on_press(search)),
        )
        .child(scopes)
        .child(
            view()
                .gap(space::S2)
                .style_when(move || !idle(), |s| s.hidden())
                .bind_opacity(&fade)
                .child(typeset(text(props.recent_heading), text::BODY).text_color(color::muted_foreground))
                .child(view().flex_row().flex_wrap().gap(space::S2).child(each(props.recent, SharedString::clone, past))),
        )
}
