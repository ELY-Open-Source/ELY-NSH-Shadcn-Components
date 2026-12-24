//! 0165 TabBar: the main sections of a phone app along the bottom of the screen, an icon over each name.

use nsh_core::{element::linked_signal, prelude::*};

use crate::{
    styled::{
        icon::IconGlyph,
        look::told,
        nav_item::{NavItemVariant, nav_item},
    },
    tokens::{color, radius, shadow, space, stroke},
};

/// The look of a [`TabBar`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TabBarVariant {
    /// As wide as the screen, a line between it and the page.
    #[default]
    Default,
    /// A rounded card with a shadow, off the screen's edges.
    Floating,
}

/// The props of [`TabBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabBarProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The names of the sections, three to five short ones.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The icon over each name.
    #[prop(default)]
    pub glyphs: Prop<Vec<IconGlyph>>,
    /// The count on each icon; 0 shows none.
    #[prop(default)]
    pub badges: Prop<Vec<u32>>,
    /// What screen readers say for a count, `{n}` the number.
    #[prop(default)]
    pub badge: Prop<SharedString>,
    /// The index of the section the user is in.
    #[prop(default)]
    pub current: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TabBarVariant>,
}

/// What a [`TabBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabBarEvent {
    /// A section was chosen: its index.
    #[args(index)]
    Change(u32),
}

/// Links of equal width; a pill springs open behind the icon of the current one.
#[component]
pub fn TabBar(props: TabBarProps, cx: Scope<TabBarEvent>) -> impl IntoElement {
    let floating = move || props.variant.get() == TabBarVariant::Floating;
    let current = linked_signal(move || props.current.get());
    let item = move |index: ReadSignal<usize>, _: ReadSignal<usize>| {
        let i = index.get_untracked();
        nav_item()
            .label(move || props.items.with(|t| t.get(i).cloned().unwrap_or_default()))
            .glyph(move || props.glyphs.with(|g| g.get(i).copied()))
            .count(move || props.badges.with(|b| b.get(i).copied().unwrap_or_default()))
            .count_label(props.badge)
            .current(move || current.get() as usize == i)
            .variant(NavItemVariant::Bar)
            .on_press(move || {
                current.set(i as u32);
                cx.emit(TabBarEvent::Change(i as u32));
            })
            .basis(space::S0)
    };
    let sections = told(props.items);
    let bar = view()
        .flex_row()
        .px(space::S1)
        .bg(color::background)
        .border_color(color::border)
        .style_with(move |s| if floating() { s.border(stroke::BORDER).rounded(radius::XL).bg(color::card).shadow(shadow::MD) } else { s.border_t(stroke::BORDER) })
        .child(each(move || sections.get(), |i: &usize| *i, item));
    view().role(AccessibilityRole::Navigation).label(props.label).w_full().style_when(floating, |s| s.p(space::S3)).style_when(move || sections.with(Vec::is_empty), |s| s.hidden()).child(bar)
}
