//! 0114 NavItem: a destination of the app's navigation, a glyph and its name with an alert count; the current one lights a vermilion rail that grows from its middle (reference image 7 sidebar, image 4 bottom bar).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        badge::{BadgeVariant, badge},
        icon::{IconGlyph, icon},
        text::typeset,
    },
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of a [`NavItem`]; `rail` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum NavItemVariant {
    /// A sidebar row: glyph, name and count, the rail at its left edge.
    #[default]
    Rail,
    /// A bottom bar cell: the glyph over the name, the rail along its top edge; the cells share the bar equally.
    Bar,
}

/// The props of [`NavItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavItemProps {
    /// The destination's name, upper case; screen readers hear a link.
    pub label: Prop<SharedString>,
    /// The glyph before the name.
    #[prop(default)]
    pub glyph: Prop<IconGlyph>,
    /// The count on its badge; 0 shows none.
    #[prop(default)]
    pub count: Prop<u32>,
    /// What screen readers say for the count, `{n}` the number.
    #[prop(default)]
    pub count_label: Prop<SharedString>,
    /// The page the user is on; screen readers say it is the current page.
    #[prop(default)]
    pub current: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<NavItemVariant>,
}

/// What a [`NavItem`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NavItemEvent {
    /// It was pressed.
    Press,
}

/// A press, Return or Space reports; the rail grows over `BASE` while current.
#[component]
pub fn NavItem(props: NavItemProps, cx: Scope<NavItemEvent>) -> impl IntoElement {
    let (variant, current) = (props.variant, props.current);
    let bar = move || variant.get() == NavItemVariant::Bar;
    let rail = animated_value(if current.get_untracked() { 1.0 } else { 0.0 });
    effect(move || animate(&rail, if current.get() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    state_transition(nsh_base::link())
        .current(current)
        .accessibility_label(move || Some(props.label.get()))
        .on_press(move || cx.emit(NavItemEvent::Press))
        .relative()
        .flex_row()
        .items_center()
        .gap(space::S3)
        .min_h(move || touch_height(size::CONTROL_LARGE))
        .px(space::S3)
        .style_when(bar, |s| s.flex_col().justify_center().gap(space::S1).px(space::S1).flex_1())
        .bg(move || if current.get() { color::muted() } else { AdaptiveColor::TRANSPARENT })
        .text_color(move || if current.get() { color::foreground() } else { color::muted_foreground() })
        .hover(|s| s.text_color(color::foreground).bg(color::muted))
        .focus_visible(|s| s.text_color(color::ring))
        .child(dynamic(move || {
            let mark = view().absolute().bg(color::primary).bind_transform(if bar() { TransformKind::ScaleX } else { TransformKind::ScaleY }, &rail);
            if bar() {
                mark.left(space::S0).right(space::S0).top(space::S0).h(stroke::BORDER)
            } else {
                mark.top(space::S0).bottom(space::S0).left(space::S0).w(stroke::BORDER)
            }
        }))
        .child(icon().glyph(props.glyph).size(Size::Small))
        .child(typeset(text(props.label).number_of_lines(1), text::LABEL).style_when(move || !bar(), |s| s.flex_grow(1.0)))
        .child(dynamic(move || {
            (props.count.get() > 0).then(|| {
                badge()
                    .label(props.count.get().to_string())
                    .announce(props.count_label.with(|l| l.replace("{n}", &props.count.get().to_string())))
                    .variant(BadgeVariant::Default)
                    .size(Size::Small)
                    .style_when(bar, |s| s.absolute().top(space::S1).right(space::S1))
            })
        }))
}
