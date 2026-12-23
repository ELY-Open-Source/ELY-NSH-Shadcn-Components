//! 0295 LargeTitleHeader: a screen under a large title that hands over to a small one in the bar as it scrolls.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconButtonVariant, icon_button, search_field,
    styled::{icon::IconGlyph, text::typeset},
    tokens::{color, size, space, stroke, text},
};

/// The look of a [`LargeTitleHeader`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LargeTitleHeaderVariant {
    /// The small title in the middle of the bar.
    #[default]
    Default,
    /// The small title at the start of the bar, with room for a longer one.
    Leading,
}

/// The props of [`LargeTitleHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LargeTitleHeaderProps {
    /// The screen's title, large at rest and small in the bar once scrolled.
    pub title: Prop<SharedString>,
    /// The line under the large title; empty shows none.
    #[prop(default)]
    pub subtitle: Prop<SharedString>,
    /// Shown in the empty search field, which screen readers name by it; empty shows no field.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// What screen readers say for the add button, the settings button and the one that empties the search field; a button without one is left out.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LargeTitleHeaderVariant>,
    /// The content of the screen, which scrolls with the large title.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// What a [`LargeTitleHeader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LargeTitleHeaderEvent {
    /// A button of the bar was pressed: `0` add, `1` settings.
    #[args(index)]
    Action(u32),
    /// The text in the search field changed.
    #[args(query)]
    Search(SharedString),
}

/// The place of the clear button's label, after those of the buttons in the bar.
const CLEAR: usize = 2;

/// How large the title grows while the screen is pulled down.
const PULLED: f32 = 1.1;

/// Fills its frame and scrolls in it; the scroll offset moves the titles natively.
#[component]
pub fn LargeTitleHeader(props: LargeTitleHeaderProps, cx: Scope<LargeTitleHeaderEvent>) -> impl IntoElement {
    let y = animated_value(0.0);
    let leading = move || props.variant.get() == LargeTitleHeaderVariant::Leading;
    let label = move |i: usize| Prop::bind(move || props.labels.with(|l| l.get(i).cloned()).unwrap_or_default());
    // The small title comes while the last line of the large one goes under the bar.
    let gone = space::S2.0 + text::H1.line_height.0;
    let over = [gone / 2.0, gone];
    let small = y.interpolate(&over, &[0.0, 1.0]);
    let named = move |i: usize| props.labels.with(|l| l.get(i).is_some_and(|l| !l.is_empty()));
    let action = move |i: u32, glyph: IconGlyph| {
        when(move || named(i as usize), move || {
            icon_button().glyph(glyph).label(label(i as usize)).variant(IconButtonVariant::Ghost).on_press(move || cx.emit(LargeTitleHeaderEvent::Action(i)))
        })
    };
    // A centered title keeps clear of the buttons on both sides.
    let buttons = move || ((size::CONTROL + space::S2) * (0..CLEAR).filter(|i| named(*i)).count() as f32).max(space::S4);
    let handed = view()
        .absolute()
        .top(space::S0)
        .bottom(space::S0)
        .left(move || if leading() { space::S4 } else { buttons() })
        .right(buttons)
        .items_center()
        .justify_center()
        .style_when(leading, |s| s.items_start())
        .accessibility_elements_hidden(true)
        .bind_opacity(&small)
        .bind_transform(TransformKind::TranslateY, &y.interpolate(&over, &[space::S2.0, 0.0]))
        .child(typeset(text(props.title).number_of_lines(1), text::TITLE).text_color(color::foreground));
    let bar = view()
        .h(size::HEADER)
        .flex_row()
        .items_center()
        .justify_end()
        .gap(space::S2)
        .px(space::S2)
        .child(handed)
        .child(action(0, IconGlyph::Plus))
        .child(action(1, IconGlyph::Settings))
        .child(view().absolute().left(space::S0).right(space::S0).bottom(space::S0).h(stroke::BORDER).bg(color::border).bind_opacity(&small));
    let large = typeset(text(props.title), text::H1)
        .role(AccessibilityRole::Header)
        .origin_left()
        .bind_transform(TransformKind::Scale, &y.interpolate(&[-size::CONTROL.0 * 2.0, 0.0], &[PULLED, 1.0]))
        .text_color(color::foreground);
    let head = view()
        .gap(space::S1)
        .px(space::S4)
        .pt(space::S2)
        .pb(space::S4)
        .child(large)
        .child(when(move || !props.subtitle.with(|s| s.is_empty()), move || typeset(text(props.subtitle), text::BODY).text_color(color::muted_foreground)))
        .child(when(move || !props.placeholder.with(|p| p.is_empty()), move || {
            view().pt(space::S3).child(
                search_field()
                    .label(props.placeholder)
                    .placeholder(props.placeholder)
                    .clear(label(CLEAR))
                    .on_change(move |t: &String| cx.emit(LargeTitleHeaderEvent::Search(SharedString::from(t.clone())))),
            )
        }));
    view()
        .size_full()
        .min_h(size::CONTROL * 12.0)
        .overflow_hidden()
        .bg(color::background)
        .child(bar)
        .child(scroll().flex_1().scroll_value(&y).child(head).child(view().child(props.children)))
}
