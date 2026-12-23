//! 0131 SearchBar: scope tabs over a search field and its key; recent searches wait under it while it is empty (reference image 3 SEARCH, image 2 keys).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, SearchFieldVariant, Size, TabVariant, button,
    adaptive::touch_height,
    motion::{animate, state_transition},
    search_field,
    styled::{
        icon::{IconGlyph, icon},
        text::typeset,
    },
    tab,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`SearchBar`]; `docked` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SearchBarVariant {
    /// Across the page over an ink rule.
    #[default]
    Docked,
    /// A framed card.
    Inset,
}

/// The props of [`SearchBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SearchBarProps {
    /// Shown in the empty field; screen readers name the field by it.
    pub placeholder: Prop<SharedString>,
    /// The scopes, as tabs over the field; empty shows none.
    #[prop(default)]
    pub scopes: Prop<Vec<SharedString>>,
    /// What screen readers call the scope tabs.
    pub scope_label: Prop<SharedString>,
    /// The search key's label.
    pub submit: Prop<SharedString>,
    /// The heading over the recent searches.
    #[prop(default)]
    pub recent_heading: Prop<SharedString>,
    /// Recent searches, newest first; empty shows none.
    #[prop(default)]
    pub recent: Prop<Vec<SharedString>>,
    /// What screen readers hear on the clear key.
    pub clear: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SearchBarVariant>,
}

/// What a [`SearchBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SearchBarEvent {
    /// Return, the key or a recent search: the scope and the query.
    #[args(scope, query)]
    Search(u32, String),
}

/// A search bar; the recent searches fade out as typing starts and in when the field empties.
#[component]
pub fn SearchBar(props: SearchBarProps, cx: Scope<SearchBarEvent>) -> impl IntoElement {
    let inset = move || props.variant.get() == SearchBarVariant::Inset;
    let (scope, query) = (signal(0_u32), signal(String::new()));
    let search = move || cx.emit(SearchBarEvent::Search(scope.get_untracked(), query.get_untracked()));
    let idle = move || query.with(String::is_empty) && !props.recent.with(Vec::is_empty);
    let fade = animated_value(1.0);
    effect(move || animate(&fade, if idle() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let scope_tab = move |name: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        tab()
            .label(name)
            .selected(Prop::bind(move || scope.get() == index.get() as u32))
            .variant(TabVariant::Underline)
            .size(Size::Small)
            .on_press(move || scope.set(index.get_untracked() as u32))
    };
    let chip = move |past: ReadSignal<SharedString>, _: ReadSignal<usize>| {
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(past.get()))
            .on_press(move || {
                query.set(past.get_untracked().to_string());
                search();
            })
            .flex_row()
            .items_center()
            .gap(space::S1)
            .h(touch_height(size::CONTROL_SMALL))
            .px(space::S2)
            .rounded(radius::KEY)
            .border(stroke::HAIRLINE)
            .border_color(color::border)
            .text_color(color::muted_foreground)
            .hover(|s| s.border_color(color::foreground).text_color(color::foreground))
            .focus_visible(|s| s.border_color(color::ring))
            .child(icon().glyph(IconGlyph::ArrowUpRight).size(Size::Small))
            .child(typeset(text(past).number_of_lines(1), text::LABEL))
    };
    view()
        .w_full()
        .gap(space::S2)
        .p(move || if inset() { space::S3 } else { space::S0 })
        .rounded(radius::MICRO)
        .border(move || if inset() { stroke::HAIRLINE } else { space::S0 })
        .border_color(color::foreground)
        .bg(move || if inset() { color::card() } else { AdaptiveColor::TRANSPARENT })
        .child(dynamic(move || {
            (!props.scopes.with(Vec::is_empty)).then(|| {
                view()
                    .accessible(true)
                    .role(AccessibilityRole::Tablist)
                    .label(props.scope_label)
                    .flex_row()
                    .flex_wrap()
                    .border_b(stroke::HAIRLINE)
                    .border_color(color::border)
                    .child(each(props.scopes, SharedString::clone, scope_tab))
            })
        }))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .pb(move || if inset() { space::S0 } else { space::S2 })
                .border_b(move || if inset() { space::S0 } else { stroke::BORDER })
                .border_color(color::foreground)
                .child(
                    view().flex_grow(1.0).flex_shrink(1.0).child(
                        search_field()
                            .label(props.placeholder)
                            .placeholder(props.placeholder)
                            .value(Prop::bind(move || SharedString::from(query.get())))
                            .clear(props.clear)
                            .variant(SearchFieldVariant::Outline)
                            .on_change(move |t: &String| query.set(t.clone()))
                            .on_submit(move |_: &String| search())
                            .on_clear(move || query.set(String::new())),
                    ),
                )
                .child(button().label(props.submit).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || search())),
        )
        .child(
            view()
                .gap(space::S2)
                .style_when(move || !idle(), |s| s.hidden())
                .bind_opacity(&fade)
                .bind_transform(TransformKind::TranslateY, &fade.interpolate(&[0.0, 1.0], &[-space::S1.0, 0.0]))
                .child(typeset(text(props.recent_heading), text::MICRO).uppercase().text_color(color::muted_foreground))
                .child(view().flex_row().flex_wrap().gap(space::S2).child(each(props.recent, SharedString::clone, chip))),
        )
}
