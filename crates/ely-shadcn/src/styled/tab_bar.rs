//! 0165 TabBar: the app's main sections in a bar along the bottom, a glyph over each name with its alert count (reference image 4 transport keys, image 2 key row).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    NavItemVariant, nav_item,
    motion::animate,
    styled::icon::IconGlyph,
    tokens::{color, motion, radius, space, stroke},
};

/// The look of a [`TabBar`]; `docked` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TabBarVariant {
    /// Full width along the bottom edge, ruled in ink above.
    #[default]
    Docked,
    /// A framed plate floating off the edges.
    Floating,
}

/// The props of [`TabBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabBarProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The section names.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The glyph over each name.
    #[prop(default)]
    pub glyphs: Prop<Vec<IconGlyph>>,
    /// The alert count of each section; 0 shows none.
    #[prop(default)]
    pub badges: Prop<Vec<u32>>,
    /// What screen readers hear for a count; `{n}` is the count.
    #[prop(default)]
    pub badge: Prop<SharedString>,
    /// The section the user is in.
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

/// A bottom bar: a vermilion block slides under the chosen section.
#[component]
pub fn TabBar(props: TabBarProps, cx: Scope<TabBarEvent>) -> impl IntoElement {
    let floating = move || props.variant.get() == TabBarVariant::Floating;
    let current = signal(props.current.get_untracked());
    effect(move || current.set(props.current.get()));
    let wide = signal(0.0_f32);
    let count = move || props.items.with(Vec::len).max(1);
    let x = animated_value(0.0);
    effect(move || animate(&x, wide.get() / count() as f32 * current.get() as f32, motion::BASE, motion::OUT));
    let slot = move |i: usize| {
        nav_item()
            .label(move || props.items.with(|t| t.get(i).cloned().unwrap_or_default()))
            .glyph(move || props.glyphs.with(|g| g.get(i).copied().unwrap_or_default()))
            .count(move || props.badges.with(|b| b.get(i).copied().unwrap_or_default()))
            .count_label(props.badge)
            .current(move || current.get() as usize == i)
            .variant(NavItemVariant::Bar)
            .on_press(move || {
                current.set(i as u32);
                cx.emit(TabBarEvent::Change(i as u32));
            })
            .flex_1()
            .basis(space::S0)
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Navigation)
        .label(props.label)
        .relative()
        .w_full()
        .flex_row()
        .bg(color::card)
        .border_t(stroke::BORDER)
        .border_color(color::foreground)
        .style_when(floating, |s| s.m(space::S2).border(stroke::BORDER).rounded(radius::MICRO).overflow_hidden())
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(
            view()
                .absolute()
                .bottom(space::S0)
                .left(space::S0)
                .w(move || Length::from(px(wide.get() / count() as f32)))
                .h(space::S1)
                .bg(color::accent)
                .bind_transform(TransformKind::TranslateX, &x),
        )
        .child(dynamic(move || view().flex_row().flex_1().children((0..props.items.with(Vec::len)).map(slot))))
}
