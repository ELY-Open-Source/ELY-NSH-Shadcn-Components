//! 0295 LargeTitleHeader: a screen head whose large title slides up and fades under its content as it scrolls, handing over to the small title in the bar, with a filter field and action keys (reference image 3 mono headings, image 4 rule bands).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::state_transition,
    styled::{
        icon::{IconGlyph, icon},
        text::typeset,
        text_field::{entry, field_box},
    },
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`LargeTitleHeader`]; `plain` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LargeTitleHeaderVariant {
    /// The bar on the background, its rule showing once the title folds.
    #[default]
    Plain,
    /// The bar in ink, the small title in light type.
    Ink,
}

/// The props of [`LargeTitleHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LargeTitleHeaderProps {
    /// The screen title.
    pub title: Prop<SharedString>,
    /// The line under the large title.
    #[prop(default)]
    pub subtitle: Prop<SharedString>,
    /// The filter field's placeholder; empty hides the field.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// What screen readers call the add and settings keys.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LargeTitleHeaderVariant>,
    /// The screen content under the head.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// What a [`LargeTitleHeader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LargeTitleHeaderEvent {
    /// An action key was pressed: 0 add, 1 settings.
    #[args(index)]
    Action(u32),
    /// The filter text changed.
    #[args(query)]
    Search(SharedString),
}

/// A large title head: the scroll offset drives the fold natively, with no engine work per frame; pulled down, the title drops with the pull.
#[component]
pub fn LargeTitleHeader(props: LargeTitleHeaderProps, cx: Scope<LargeTitleHeaderEvent>) -> impl IntoElement {
    let y = animated_value(0.0);
    let ink = move || props.variant.get() == LargeTitleHeaderVariant::Ink;
    let fore = move || if ink() { color::inverse_foreground() } else { color::foreground() };
    let fold = (space::S8.0, space::S9.0);
    let small = y.interpolate(&[fold.0, fold.1], &[0.0, 1.0]);
    let query = signal(String::new());
    let key = move |at: usize, glyph: IconGlyph| {
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(props.labels.with(|l| l.get(at).cloned().unwrap_or_default())))
            .on_press(move || cx.emit(LargeTitleHeaderEvent::Action(at as u32)))
            .hit_slop(move || touch_slop(nsh_core::Size::new(size::CONTROL, size::CONTROL)))
            .size(size::CONTROL)
            .items_center()
            .justify_center()
            .rounded(radius::MICRO)
            .text_color(fore)
            .hover(|s| s.bg(color::muted).text_color(color::foreground))
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(icon().glyph(glyph).size(Size::Small))
    };
    let bar = view()
        .accessible(true)
        .role(AccessibilityRole::Header)
        .label(props.title)
        .relative()
        .flex_row()
        .items_center()
        .justify_end()
        .gap(space::S1)
        .h(touch_height(size::PANEL_HEADER))
        .px(space::S2)
        .bg(move || if ink() { color::inverse() } else { color::background() })
        .child(
            view()
                .absolute()
                .left(space::S0)
                .right(space::S0)
                .items_center()
                .bind_opacity(&small)
                .bind_transform(TransformKind::TranslateY, &y.interpolate(&[fold.0, fold.1], &[space::S2.0, 0.0]))
                .child(typeset(text(props.title), text::LABEL).text_color(fore)),
        )
        .child(key(0, IconGlyph::Plus))
        .child(key(1, IconGlyph::Settings))
        .child(view().absolute().left(space::S0).right(space::S0).bottom(space::S0).h(stroke::BORDER).bg(fore).bind_opacity(&small));
    let search = field_box(view(), Prop::from(Size::Default), Prop::from(false), Prop::from(false))
        .h(touch_height(size::CONTROL))
        .mt(space::S3)
        .style_when(move || props.placeholder.with(|p| p.is_empty()), |s| s.hidden())
        .child(view().text_color(color::muted_foreground).child(icon().glyph(IconGlyph::Search).size(Size::Small)))
        .child(
            entry(nsh_base::input(), Prop::from(Size::Default), Prop::from(false))
                .value(query)
                .placeholder(move || props.placeholder.get().to_string())
                .label(move || props.placeholder.get().to_string())
                .on_change(move |t: &str| {
                    query.set(t.to_string());
                    cx.emit(LargeTitleHeaderEvent::Search(SharedString::from(t.to_string())));
                }),
        );
    let head = view()
        .px(space::S4)
        .pt(space::S2)
        .pb(space::S4)
        .gap(space::S1)
        .child(
            view()
                .bind_opacity(&y.interpolate(&[space::S0.0, fold.0], &[1.0, 0.0]))
                .bind_transform(TransformKind::TranslateY, &y.interpolate(&[-space::S9.0, space::S0.0, fold.1], &[space::S5.0, space::S0.0, space::S5.0]))
                .gap(space::S1)
                .child(typeset(text(props.title), text::READOUT_XL).number_of_lines(1).text_color(color::foreground))
                .child(view().w(space::S9).h(space::S1).bg(color::accent).bind_transform(TransformKind::ScaleX, &y.interpolate(&[space::S0.0, fold.0], &[1.0, 0.0]))),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(view().size(space::S2).rounded(radius::PILL).bg(color::signal))
                .child(typeset(text(props.subtitle), text::BODY).text_color(color::muted_foreground)),
        )
        .child(search);
    view()
        .size_full()
        .min_h(size::CONTROL * 12.0)
        .bg(color::background)
        .overflow_hidden()
        .child(bar)
        .child(scroll().flex_1().scroll_value(&y).child(head).child(view().child(props.children)))
}
