//! 0114 NavItem: a destination of the app's navigation, a row of a sidebar or a cell of a bottom bar, with a count.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::{spring, state_transition},
    styled::{
        badge::{BadgeVariant, badge},
        icon::{IconGlyph, icon},
        look::ringed,
        text::typeset,
    },
    tokens::{TypeStyle, color, motion, radius, size, space, text},
};

/// The look of a [`NavItem`]; `rail` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum NavItemVariant {
    /// A row of a sidebar: the glyph, the name and the count, shaded and in medium type while current.
    #[default]
    Rail,
    /// A cell of a bottom bar: the glyph over the name, a pill behind the glyph while current; the cells share the bar equally.
    Bar,
}

/// The props of [`NavItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavItemProps {
    /// The destination's name; screen readers hear a link.
    pub label: Prop<SharedString>,
    /// A glyph before the name.
    pub glyph: Prop<Option<IconGlyph>>,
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

/// A press, Return or Space reports; the pill of a bottom bar's cell springs open from its middle.
#[component]
pub fn NavItem(props: NavItemProps, cx: Scope<NavItemEvent>) -> impl IntoElement {
    let current = props.current;
    let bar = move || props.variant.get() == NavItemVariant::Bar;
    let pill = animated_value(if current.get_untracked() { 1.0 } else { 0.0 });
    effect(move || spring(&pill, if current.get() { 1.0 } else { 0.0 }, motion::SNAP));
    let count = move |look: BadgeVariant| {
        (props.count.get() > 0).then(|| {
            badge()
                .label(props.count.get().to_string())
                .announce(props.count_label.with(|l| l.replace("{n}", &props.count.get().to_string())))
                .variant(look)
                .size(Size::Small)
        })
    };
    let content = dynamic(move || {
        if bar() {
            view()
                .items_center()
                .gap(space::S1)
                .child(
                    view()
                        .w(space::S12)
                        .h(space::S6)
                        .items_center()
                        .justify_center()
                        .child(view().absolute().inset(space::S0).rounded(radius::FULL).bg(color::accent).bind_opacity(&pill).bind_transform(TransformKind::ScaleX, &pill))
                        .child(dynamic(move || props.glyph.get().map(|glyph| icon().glyph(glyph))))
                        .child(dynamic(move || count(BadgeVariant::Default).map(|b| view().absolute().top(-space::S1).left(relative(0.5)).ml(space::S1).child(b)))),
                )
                .child(typeset(text(props.label).number_of_lines(1), TypeStyle { weight: text::LABEL.weight, ..text::CAPTION }))
        } else {
            view()
                .w_full()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(dynamic(move || props.glyph.get().map(|glyph| icon().glyph(glyph).size(Size::Small))))
                .child(typeset(text(props.label).number_of_lines(1), text::BODY).style_when(move || current.get(), |s| s.font_weight(FontWeight(text::LABEL.weight))).flex_1())
                .child(dynamic(move || count(BadgeVariant::Secondary)))
        }
    });
    let link = nsh_base::link()
        .current(current)
        .accessibility_label(move || Some(props.label.get()))
        .on_press(move || cx.emit(NavItemEvent::Press))
        .min_h(touch_height(size::CONTROL_SMALL))
        .min_w(touch_min())
        .justify_center()
        .px(space::S2)
        .rounded(radius::MD)
        .text_color(move || if current.get() { color::foreground() } else { color::muted_foreground() })
        .bg(move || if current.get() && !bar() { color::accent() } else { AdaptiveColor::TRANSPARENT })
        .style_when(bar, |s| s.flex_1().items_center().px(space::S0).py(space::S2))
        .hover(move |s| s.text_color(color::foreground).style_when(move || !bar(), |s| s.bg(color::accent)))
        .focus_visible(ringed)
        .child(content);
    state_transition(link)
}
