//! 0173 NavigationRail: the app's destinations in a narrow column at the side, its main action on top (reference image 2 channel strip, image 4 transport column).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconButtonVariant, NavItemVariant, Size, icon_button, nav_item,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{icon::{IconGlyph, icon}, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`NavigationRail`]; `rail` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum NavigationRailVariant {
    /// A narrow column: glyphs over their names; the menu key widens it.
    #[default]
    Rail,
    /// Wide from the start: names beside the glyphs.
    Expanded,
}

/// The props of [`NavigationRail`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationRailProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The destinations.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The glyph of each destination.
    #[prop(default)]
    pub glyphs: Prop<Vec<IconGlyph>>,
    /// The destination the user is at.
    #[prop(default)]
    pub current: Prop<u32>,
    /// The main action's name, on the plate at the top; empty shows none.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// What screen readers hear on the key that widens and narrows it.
    #[prop(default)]
    pub menu: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<NavigationRailVariant>,
}

/// What a [`NavigationRail`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NavigationRailEvent {
    /// A destination was chosen: its index.
    #[args(index)]
    Change(u32),
    /// The main action was pressed.
    Action,
}

/// A rail: the action plate's record dot breathes, widening slides the names in beside the glyphs.
#[component]
pub fn NavigationRail(props: NavigationRailProps, cx: Scope<NavigationRailEvent>) -> impl IntoElement {
    let wide = signal(props.variant.get_untracked() == NavigationRailVariant::Expanded);
    effect(move || wide.set(props.variant.get() == NavigationRailVariant::Expanded));
    let current = signal(props.current.get_untracked());
    effect(move || current.set(props.current.get()));
    let breathe = animated_value(1.0);
    if !reduce_motion() {
        breathe.keyframes([Keyframe::new(1.0), Keyframe::new(0.4), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).easing(motion::OUT).infinite());
    }
    let open = animated_value(if wide.get_untracked() { 1.0 } else { 0.0 });
    effect(move || animate(&open, if wide.get() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let action = state_transition(nsh_base::button())
        .accessibility_label(move || Some(props.action.get()))
        .on_press(move || cx.emit(NavigationRailEvent::Action))
        .flex_row()
        .items_center()
        .justify_center()
        .gap(space::S2)
        .min_h(touch_height(size::CONTROL_LARGE))
        .mx(space::S2)
        .rounded(radius::KEY)
        .bg(color::accent)
        .hover(|s| s.opacity(0.85))
        .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
        .style_when(move || props.action.with(|a| a.is_empty()), |s| s.hidden())
        .child(view().text_color(color::accent_foreground).bind_opacity(&breathe).child(icon().glyph(IconGlyph::Record).size(Size::Small)))
        .child(typeset(text(props.action), text::LABEL).uppercase().text_color(color::accent_foreground));
    let slot = move |i: usize| {
        nav_item()
            .label(move || props.items.with(|t| t.get(i).cloned().unwrap_or_default()))
            .glyph(move || props.glyphs.with(|g| g.get(i).copied().unwrap_or_default()))
            .current(move || current.get() as usize == i)
            .variant(move || if wide.get() { NavItemVariant::Rail } else { NavItemVariant::Bar })
            .on_press(move || {
                current.set(i as u32);
                cx.emit(NavigationRailEvent::Change(i as u32));
            })
            .bind_transform(TransformKind::TranslateX, &open.interpolate(&[0.0, 1.0], &[0.0, space::S1.0]))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Navigation)
        .label(props.label)
        .h_full()
        .w(move || if wide.get() { space::S9 * 4.0 } else { space::S9 * 1.75 })
        .gap(space::S2)
        .py(space::S2)
        .bg(color::card)
        .border_r(stroke::BORDER)
        .border_color(color::foreground)
        .child(
            view().items_center().child(
                icon_button().glyph(IconGlyph::Menu).label(props.menu).variant(IconButtonVariant::Quiet).on_press(move || wide.update(|w| *w = !*w)),
            ),
        )
        .child(action)
        .child(view().mx(space::S2).h(stroke::HAIRLINE).bg(color::border))
        .child(dynamic(move || view().gap(space::S1).children((0..props.items.with(Vec::len)).map(slot))))
}
