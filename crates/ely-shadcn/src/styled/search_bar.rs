//! 0131 SearchBar: a search field with its button, tabs for where to search and the searches before.

use nsh_core::{FadingEdge, prelude::*};

use crate::{
    ButtonVariant, Size, TabVariant, button, search_field, tab,
    adaptive::touch_height,
    motion::animate,
    styled::{icon::IconGlyph, look::{self, says}, text::typeset},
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
    /// Where to search, as tabs under the field; empty shows none, and a place without a name is left out.
    #[prop(default)]
    pub scopes: Prop<Vec<SharedString>>,
    /// What screen readers call the tabs.
    pub scope_label: Prop<SharedString>,
    /// The search button's label; empty shows no button.
    pub submit: Prop<SharedString>,
    /// The heading over the searches before; empty shows none.
    #[prop(default)]
    pub recent_heading: Prop<SharedString>,
    /// The searches before, newest first, shown while the field is empty; an empty list or text shows nothing.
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
    /// Return, the button or a search before was pressed: the index of the scope, 0 without scopes, and the query.
    #[args(scope, query)]
    Search(u32, String),
}

/// A search before is run again by a press, which hands the focus on to the search button; they fade in when the field empties.
#[component]
pub fn SearchBar(props: SearchBarProps, cx: Scope<SearchBarEvent>) -> impl IntoElement {
    let (picked, query) = (signal(0_u32), signal(String::new()));
    let places = computed(move || props.scopes.with(|s| (0..s.len()).filter(|i| says(&s[*i])).collect::<Vec<_>>()));
    // A place that went, or has no name, gives way to the named one before it, else to the first.
    let scope = computed(move || places.with(|p| p.iter().rfind(|i| **i <= picked.get() as usize).or(p.first()).copied().unwrap_or_default() as u32));
    let search = move || cx.emit(SearchBarEvent::Search(scope.get_untracked(), query.get_untracked()));
    let before = move || props.recent.with(|r| r.iter().filter(|r| says(r)).cloned().collect::<Vec<_>>());
    let idle = move || query.with(String::is_empty) && !before().is_empty();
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
    let scope_tab = move |at: ReadSignal<usize>, _: ReadSignal<usize>| {
        let i = at.get_untracked();
        tab()
            .label(Prop::bind(move || props.scopes.with(|s| s.get(i).cloned()).unwrap_or_default()))
            .selected(Prop::bind(move || scope.get() == i as u32))
            .variant(TabVariant::Line)
            .on_press(move || picked.set(i as u32))
    };
    // The strip lies over the rule under it, so that the line of the chosen tab covers the rule.
    let scopes = when(move || places.with(|p| !p.is_empty()), move || {
        view().border_b(stroke::BORDER).border_color(color::border).child(
            scroll()
                .horizontal()
                .fading_edge_length(|| FadingEdge::both(space::S6))
                .mb(-stroke::BORDER)
                .child(nsh_base::tabs().accessibility_label(move || Some(props.scope_label.get())).flex_row().gap(space::S1).pb(stroke::BORDER).child(each(places, |i: &usize| *i, scope_tab))),
        )
    });
    let go = element_ref();
    let past = move |words: ReadSignal<SharedString>, _: ReadSignal<usize>| {
        button().label(words).icon(Some(IconGlyph::Clock)).variant(ButtonVariant::Secondary).size(Size::Small).on_press(move || {
            query.set(words.get_untracked().to_string());
            search();
            go.focus();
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
                .child(view().flex_1().min_w(space::S16 * 2.0).child(field))
                .child(look::named(move || props.submit.get(), move || button().label(props.submit).element_ref(&go).flex_shrink(1.0).h(|| touch_height(size::CONTROL)).on_press(search))),
        )
        .child(scopes)
        .child(
            view()
                .gap(space::S2)
                .style_when(move || !idle(), |s| s.hidden())
                .bind_opacity(&fade)
                .child(look::named(move || props.recent_heading.get(), move || typeset(text(props.recent_heading), text::BODY).text_color(color::muted_foreground)))
                // On touch screens the lines stand far enough apart for the touch areas of their buttons.
                .child(view().flex_row().flex_wrap().gap_x(space::S2).gap_y(if is_desktop() { space::S2 } else { space::S3 }).child(each(before, SharedString::clone, past))),
        )
}
