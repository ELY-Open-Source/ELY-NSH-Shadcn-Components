//! 0042 CheckboxGroup: options that check on their own, a column of boxes or bordered cards.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::{spring, state_transition},
    styled::{
        checkbox::{check_box, option_label},
        icon::{IconGlyph, icon},
        look::{dimmed, raised, ringed},
        radio_group::{hint, ring},
        text::typeset,
        text_field::caption,
    },
    tokens::{color, motion, opacity, radius, shadow, size, space, stroke, text},
};

/// The look of a [`CheckboxGroup`]; `list` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CheckboxGroupVariant {
    /// Boxes in a column, each with its hint under the label.
    #[default]
    List,
    /// Alias 0045 CheckCard: bordered cards side by side, each checked one's border in the primary color.
    Card,
}

/// The props of [`CheckboxGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxGroupProps {
    /// The heading above the options; screen readers name the group by it.
    pub label: Prop<SharedString>,
    /// The options' labels, in order.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// A line under each option, in the same order; missing lines show nothing.
    #[prop(default)]
    pub hints: Prop<Vec<SharedString>>,
    /// A short readout in each card's corner, in the same order (cards only).
    #[prop(default)]
    pub meta: Prop<Vec<SharedString>>,
    /// The checked options' labels; the group keeps what was pressed until the app sets another list.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CheckboxGroupVariant>,
    /// The box and type size.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`CheckboxGroup`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckboxGroupEvent {
    /// The checked options changed: their labels, in the items' order.
    Change(Vec<String>),
}

/// The mark of a check box, springing in while `shown`.
pub(crate) fn mark(glyph: IconGlyph, shown: impl Fn() -> bool + 'static) -> View {
    let pop = animated_value(if untracked(&shown) { 1.0 } else { 0.0 });
    effect(move || spring(&pop, if shown() { 1.0 } else { 0.0 }, motion::SNAP));
    view().absolute().bind_transform(TransformKind::Scale, &pop).child(icon().glyph(glyph).size(Size::Small))
}

/// `chosen` with `item` checked or cleared, in the order of `items`.
pub(crate) fn with_item(items: &[SharedString], chosen: &[SharedString], item: &SharedString, checked: bool) -> Vec<SharedString> {
    items.iter().filter(|i| if *i == item { checked } else { chosen.contains(i) }).cloned().collect()
}

/// Options that check on their own, narrowing to the width given; Tab moves between them, Space flips one.
#[component]
pub fn CheckboxGroup(props: CheckboxGroupProps, cx: Scope<CheckboxGroupEvent>) -> impl IntoElement {
    let (size, disabled) = (props.size, props.disabled);
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let card = move || props.variant.get() == CheckboxGroupVariant::Card;
    // Rows grown to `TOUCH_MIN` stand apart on their own, unless a hint fills them.
    let abut = move || touch_min().0 > 0.0 && !card() && props.hints.with(Vec::is_empty);
    let option = move |name: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let on = move || chosen.with(|c| c.contains(&name.get()));
        let edge = move || if on() { color::primary() } else { color::input() };
        let line = move |list: Prop<Vec<SharedString>>| move || list.with(|l| l.get(index.get()).cloned().unwrap_or_default());
        let (hint_text, meta_text) = (line(props.hints), line(props.meta));
        let first_line = move || ring(size.get()).1.line_height;
        let square = check_box(view(), size, on, || false, Prop::from(false))
            .style_when(card, move |s| s.group_focus_visible(move |s| s.border_color(edge).ring(space::S0)))
            .child(mark(IconGlyph::Check, on));
        let meta = dynamic(move || {
            let words = meta_text();
            (card() && !words.is_empty()).then(|| typeset(text(words).number_of_lines(1), text::CAPTION).tabular_nums().text_color(color::muted_foreground))
        });
        let title = view().flex_row().items_center().justify_between().gap(space::S2).child(option_label(text(name), size, Prop::from(false)).flex_shrink(1.0)).child(meta);
        let words = view().flex_1().gap(space::S0_5).child(title).child(dynamic(move || {
            let words = hint_text();
            (!words.is_empty()).then(|| hint(text(words)))
        }));
        let row = nsh_base::checkbox()
            .checked(move || on())
            .disabled(disabled)
            .accessibility_label(move || Some(name.get()))
            .on_change(move |next: &bool| {
                let picked = props.items.with_untracked(|items| chosen.with_untracked(|c| with_item(items, c, &name.get_untracked(), *next)));
                chosen.set(picked.clone());
                cx.emit(CheckboxGroupEvent::Change(picked.iter().map(ToString::to_string).collect()));
            })
            .group()
            .flex_row()
            .items_start()
            .gap(space::S2)
            .min_h(move || touch_height(first_line()))
            .flex_shrink(1.0)
            .w(move || if card() { Length::Auto } else { Length::from(relative(1.0)) })
            .disabled_style(dimmed)
            .style_when(abut, |s| s.items_center())
            .style_when(card, move |s| {
                s.flex_grow(1.0)
                    .basis(space::S0)
                    .min_w(size::CONTROL * 5.0)
                    .gap(space::S3)
                    .p(space::S4)
                    .rounded(radius::LG)
                    .border(stroke::BORDER)
                    .border_color(move || if on() { color::primary() } else { color::border() })
                    .bg(move || if on() { color::primary().opacity(opacity::CHOSEN) } else { raised() })
                    .shadow(shadow::XS)
            })
            .focus_visible(move |s| s.style_when(card, ringed))
            .indicator(view().h(first_line).justify_center().child(square))
            .child(words);
        state_transition(row)
    };
    view().gap(space::S3).flex_shrink(1.0).min_h(auto()).role(AccessibilityRole::Group).label(props.label).child(caption(text(props.label).number_of_lines(1))).child(
        view().flex_row().flex_wrap().gap(move || if abut() { space::S0 } else { space::S3 }).child(each(props.items, SharedString::clone, option)),
    )
}
