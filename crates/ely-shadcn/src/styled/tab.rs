//! 0113 Tab: one tab of a tab list, raised on a muted track or underlined when selected.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::{spring, state_transition},
    styled::{
        button::height,
        look::{dimmed, raised, ringed},
        text::typeset,
    },
    tokens::{color, motion, radius, shadow, space, stroke, text},
};

/// The look of a [`Tab`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TabVariant {
    /// The selected tab is raised off a muted track.
    #[default]
    Default,
    /// The selected tab is underlined, the rule growing from its middle.
    Line,
}

/// The props of [`Tab`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabProps {
    /// The words; screen readers hear a tab.
    pub label: Prop<SharedString>,
    /// The current tab of its list; the app sets it on `press`.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// No pressing.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TabVariant>,
    /// The height: 36, 32 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`Tab`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabEvent {
    /// It was pressed, or the arrow keys of its list moved to it.
    Press,
}

/// How far the selected tab of a track stands from the track's edges.
pub(crate) const INSET: Points = Points(space::S0_5.0 + stroke::BORDER.0);

/// The border of what is chosen on a track: there in dark only, where its shadow is not seen.
pub(crate) fn edge() -> AdaptiveColor {
    AdaptiveColor { light: AdaptiveColor::TRANSPARENT.light, dark: color::input().dark }
}

/// A press, Return or Space reports; the selected mark springs in.
#[component]
pub fn Tab(props: TabProps, cx: Scope<TabEvent>) -> impl IntoElement {
    let (variant, selected, disabled) = (props.variant, props.selected, props.disabled);
    let on = animated_value(if selected.get_untracked() { 1.0 } else { 0.0 });
    effect(move || spring(&on, if selected.get() { 1.0 } else { 0.0 }, motion::SNAP));
    let line = move || variant.get() == TabVariant::Line;
    state_transition(nsh_base::tab())
        .selected(selected)
        .disabled(disabled)
        .accessibility_label(move || Some(props.label.get()))
        .on_press(move || cx.emit(TabEvent::Press))
        .relative()
        .h(move || touch_height(if line() { height(props.size.get()) } else { height(props.size.get()) - INSET * 2.0 }))
        .min_w(touch_min())
        .px(move || if line() { space::S3 } else { space::S2 })
        .items_center()
        .justify_center()
        .rounded(radius::MD)
        .border(stroke::BORDER)
        .border_color(AdaptiveColor::TRANSPARENT)
        .text_color(move || if selected.get() { color::foreground() } else { color::muted_foreground() })
        .style_when(move || selected.get() && !line(), |s| s.bg(raised).border_color(edge).shadow(shadow::SM))
        .hover(|s| s.text_color(color::foreground))
        .focus_visible(ringed)
        .disabled_style(dimmed)
        .child(dynamic(move || {
            line().then(|| view().absolute().left(space::S0).right(space::S0).bottom(-stroke::BORDER).h(stroke::LINE).bg(color::foreground).bind_transform(TransformKind::ScaleX, &on))
        }))
        .child(typeset(text(props.label).number_of_lines(1), text::LABEL))
}
