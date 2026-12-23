//! 0113 Tab: one tab of a tab list, an underline drawing out from its middle, a folder tab rising into its panel, or an ink block filling up behind the label when selected (reference image 7 chart tabs, image 2 mode keys).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{button::height, text::typeset},
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`Tab`]; `underline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TabVariant {
    /// A vermilion rule under the label, drawn out from its middle.
    #[default]
    Underline,
    /// A framed folder tab whose open bottom joins the panel below.
    Folder,
    /// An ink block filling up behind the label.
    Block,
}

/// The props of [`Tab`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabProps {
    /// The words, upper case; screen readers hear a tab.
    pub label: Prop<SharedString>,
    /// The current tab of its list; the app sets it on `press`.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// No pressing; drawn gray.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TabVariant>,
    /// The height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`Tab`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabEvent {
    /// It was pressed, or the arrow keys of its list moved to it.
    Press,
}

/// A press, Return or Space reports; the selected mark comes in over `BASE`.
#[component]
pub fn Tab(props: TabProps, cx: Scope<TabEvent>) -> impl IntoElement {
    let (variant, selected, disabled) = (props.variant, props.selected, props.disabled);
    let on = animated_value(if selected.get_untracked() { 1.0 } else { 0.0 });
    effect(move || animate(&on, if selected.get() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let block = move || variant.get() == TabVariant::Block;
    let folder = move || variant.get() == TabVariant::Folder;
    let ink = move || {
        if disabled.get() {
            color::muted_foreground()
        } else if selected.get() && block() {
            color::primary_foreground()
        } else if selected.get() {
            color::foreground()
        } else {
            color::muted_foreground()
        }
    };
    state_transition(nsh_base::tab())
        .selected(selected)
        .disabled(disabled)
        .accessibility_label(move || Some(props.label.get()))
        .on_press(move || cx.emit(TabEvent::Press))
        .relative()
        .h(move || touch_height(height(props.size.get())))
        .px(move || if props.size.get() == Size::Small { space::S2 } else { space::S4 })
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded_t(move || if folder() { radius::SM } else { radius::NONE })
        .border_t(move || if folder() { stroke::BORDER } else { space::S0 })
        .border_l(move || if folder() { stroke::BORDER } else { space::S0 })
        .border_r(move || if folder() { stroke::BORDER } else { space::S0 })
        .border_color(move || if folder() && selected.get() { color::foreground() } else { color::border() })
        .bg(move || if folder() && selected.get() { color::card() } else { AdaptiveColor::TRANSPARENT })
        .text_color(ink)
        .hover(|s| s.text_color(color::foreground))
        .focus_visible(|s| s.text_color(color::ring))
        .child(dynamic(move || match variant.get() {
            TabVariant::Underline => view()
                .absolute()
                .left(space::S0)
                .right(space::S0)
                .bottom(space::S0)
                .h(stroke::BORDER)
                .bg(color::primary)
                .bind_transform(TransformKind::ScaleX, &on)
                .into_element(),
            TabVariant::Folder => view()
                .absolute()
                .left(space::S0)
                .right(space::S0)
                .top(space::S0)
                .h(stroke::BORDER)
                .bg(color::primary)
                .origin_left()
                .bind_transform(TransformKind::ScaleX, &on)
                .into_element(),
            TabVariant::Block => view().absolute().inset(space::S0).bg(color::primary).origin_bottom().bind_transform(TransformKind::ScaleY, &on).into_element(),
        }))
        .child(typeset(text(props.label).number_of_lines(1), text::LABEL))
}
