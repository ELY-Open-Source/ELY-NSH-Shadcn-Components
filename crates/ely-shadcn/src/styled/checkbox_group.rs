//! 0042 CheckboxGroup: checks under a cell strip that lights one cell per checked option; the card variant draws a vermilion rail down each checked card (reference image 2 TRISTATECHECKBOX, HOLDBUTTON segments; image 7 mode cards).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        checkbox::{check_box, option_label},
        icon::{IconGlyph, icon},
        radio_group::hint,
        text_field::caption,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`CheckboxGroup`]; `list` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CheckboxGroupVariant {
    /// Rows in a column, each with its hint under the label (image 2 TRISTATECHECKBOX).
    #[default]
    List,
    /// Alias 0045 CheckCard: framed cards side by side, a rail drawing down each checked one (image 7 mode cards).
    Card,
}

/// The props of [`CheckboxGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxGroupProps {
    /// The heading above the options, shown upper case; screen readers name the group by it.
    pub label: Prop<SharedString>,
    /// The options' labels, in order.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// A line under each option, in the same order; missing lines show nothing.
    #[prop(default)]
    pub hints: Prop<Vec<SharedString>>,
    /// A spec line at each card's foot, in the same order (cards only).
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
    /// No presses; drawn gray.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`CheckboxGroup`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckboxGroupEvent {
    /// The checked options changed: their labels, in the items' order.
    Change(Vec<String>),
}

/// Options that check on their own, narrowing to the width given; Tab moves between them, Space flips one, the strip counts them.
#[component]
pub fn CheckboxGroup(props: CheckboxGroupProps, cx: Scope<CheckboxGroupEvent>) -> impl IntoElement {
    let (variant, size, disabled) = (props.variant, props.size, props.disabled);
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let card = move || variant.get() == CheckboxGroupVariant::Card;
    let (title_type, micro) = (text::TITLE, text::MICRO);
    let cell = move |name: ReadSignal<SharedString>, _index: ReadSignal<usize>| {
        let lit = animated_value(0.0);
        effect(move || animate(&lit, if chosen.with(|c| c.contains(&name.get())) { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
        view()
            .flex_grow(1.0)
            .h(space::S1)
            .bg(color::led_off)
            .child(view().size_full().bg(move || if disabled.get() { color::disabled() } else { color::accent() }).origin_bottom().bind_transform(TransformKind::ScaleY, &lit))
    };
    let option = move |name: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let on = move || chosen.with(|c| c.contains(&name.get()));
        let (pop, rail) = (animated_value(0.0), animated_value(0.0));
        effect(move || animate(&pop, if on() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
        effect(move || animate(&rail, if on() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
        let line = move |list: Prop<Vec<SharedString>>| move || list.with(|l| l.get(index.get()).cloned().unwrap_or_default());
        let (hint_text, meta_text) = (line(props.hints), line(props.meta));
        let mark = move || {
            check_box(view(), size, on, move || false, disabled)
                .child(view().bind_transform(TransformKind::Scale, &pop).child(icon().glyph(move || if disabled.get() { IconGlyph::Close } else { IconGlyph::Check }).size(Size::Small)))
        };
        let body = dynamic(move || {
            if card() {
                view()
                    .flex_grow(1.0)
                    .flex_shrink(1.0)
                    .gap(space::S2)
                    .p(space::S3)
                    .child(
                        view().flex_row().items_center().gap(space::S2).child(mark()).child(
                            text(name)
                                .number_of_lines(1)
                                .flex_shrink(1.0)
                                .font_family(title_type.font)
                                .font_weight(FontWeight(title_type.weight))
                                .text_size(title_type.size)
                                .line_height(title_type.line_height)
                                .uppercase()
                                .text_color(move || if disabled.get() { color::disabled() } else { color::foreground() }),
                        ),
                    )
                    .child(hint(text(hint_text)))
                    .child(
                        text(meta_text)
                            .pt(space::S2)
                            .border_t(stroke::HAIRLINE)
                            .border_color(color::border)
                            .font_family(micro.font)
                            .font_weight(FontWeight(micro.weight))
                            .text_size(micro.size)
                            .line_height(micro.line_height)
                            .uppercase()
                            .text_color(move || if on() && !disabled.get() { color::foreground() } else { color::muted_foreground() }),
                    )
                    .into_element()
            } else {
                view()
                    .flex_grow(1.0)
                    .flex_row()
                    .items_start()
                    .gap(space::S2)
                    .py(space::S2)
                    .child(mark())
                    .child(view().flex_shrink(1.0).gap(space::S0).child(option_label(text(name), size, disabled)).child(dynamic(move || {
                        let words = hint_text();
                        (!words.is_empty()).then(|| hint(text(words)))
                    })))
                    .into_element()
            }
        });
        state_transition(
            nsh_base::checkbox()
                .checked(move || on())
                .disabled(disabled)
                .accessibility_label(move || Some(name.get()))
                .on_change(move |next: &bool| {
                    let tag = name.get_untracked();
                    let picked: Vec<SharedString> = props.items.with_untracked(|items| {
                        items.iter().filter(|i| if **i == tag { *next } else { chosen.with_untracked(|c| c.contains(i)) }).cloned().collect()
                    });
                    chosen.set(picked.clone());
                    cx.emit(CheckboxGroupEvent::Change(picked.iter().map(ToString::to_string).collect()));
                })
                .group()
                .flex_row()
                .flex_grow(move || if card() { 1.0_f32 } else { 0.0 })
                .flex_shrink(1.0)
                .min_w(move || if card() { size::PANEL_HEADER * 5.0 } else { space::S0 })
                .w(move || if card() { Length::Auto } else { Length::from(relative(1.0)) })
                .min_h(move || touch_height(size::CONTROL))
                .rounded(move || if card() { radius::MICRO } else { radius::NONE })
                .border(move || if card() { stroke::BORDER } else { space::S0 })
                .border_b(move || if card() { stroke::BORDER } else { stroke::HAIRLINE })
                .border_color(move || if card() && on() && !disabled.get() { color::foreground() } else { color::border() })
                .bg(color::card)
                .overflow_hidden()
                .hover(|s| s.border_color(color::foreground))
                .focus_visible(|s| s.border_color(color::ring))
                .child(dynamic(move || {
                    card().then(|| view().w(space::S1).bg(move || if disabled.get() { color::disabled() } else { color::accent() }).origin_top().bind_transform(TransformKind::ScaleY, &rail))
                }))
                .child(body),
        )
    };
    view()
        .gap(space::S2)
        .flex_shrink(1.0)
        .min_h(auto())
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(view().flex_row().gap(stroke::HAIRLINE).child(each(props.items, SharedString::clone, cell)))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap(move || if card() { space::S3 } else { space::S0 })
                .border_t(move || if card() { space::S0 } else { stroke::HAIRLINE })
                .border_color(color::border)
                .child(each(props.items, SharedString::clone, option)),
        )
}
