//! 0031 RadioGroup: one option of a set, a ring whose dot springs in, or bordered cards.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    motion::{spring, state_transition},
    styled::{
        look::{choices, dimmed, raised, ringed},
        text::typeset,
        text_field::caption,
    },
    tokens::{TypeStyle, color, motion, opacity, radius, shadow, size, space, stroke, text},
};

/// The look of a [`RadioGroup`]; `list` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum RadioGroupVariant {
    /// Rings in a column, each with its hint under the label.
    #[default]
    List,
    /// Alias 0032 RadioCard: bordered cards side by side, the chosen one's border in the primary color.
    Card,
}

/// The props of [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioGroupProps {
    /// The heading above the set; screen readers name the group by it.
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
    /// The chosen option's index; the group keeps what is chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<RadioGroupVariant>,
    /// The ring and type size.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`RadioGroup`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadioGroupEvent {
    /// Another option was chosen: its index.
    #[args(index)]
    Change(u32),
}

/// The side of a ring or box and the type of its label at `size`.
pub(crate) fn ring(size: Size) -> (Points, TypeStyle) {
    match size {
        Size::Small => (space::S3 + space::S0_5, text::LABEL),
        Size::Default => (size::ICON_SMALL, text::LABEL),
        Size::Large => (space::S5, TypeStyle { weight: text::LABEL.weight, ..text::TITLE }),
    }
}

/// The type of the line under an option.
pub(crate) fn hint<E: Styled>(element: E) -> E {
    typeset(element, text::BODY).text_color(color::muted_foreground)
}

/// A set the arrow keys move through and check, narrowing to the width given; the chosen dot springs in.
#[component]
pub fn RadioGroup(props: RadioGroupProps, cx: Scope<RadioGroupEvent>) -> impl IntoElement {
    let (variant, size, disabled) = (props.variant, props.size, props.disabled);
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let card = move || variant.get() == RadioGroupVariant::Card;
    // On touch screens an option takes half the gap on either side too.
    let tall = move || if is_desktop() { ring(size.get()).1.line_height } else { size::TOUCH_MIN - space::S3 };
    let option = move |choice: ReadSignal<(usize, SharedString)>, _: ReadSignal<usize>| {
        let (index, label) = (computed(move || choice.with(|c| c.0)), computed(move || choice.with(|c| c.1.clone())));
        let on = move || chosen.get() as usize == index.get();
        let lit = animated_value(0.0);
        effect(move || spring(&lit, if on() { 1.0 } else { 0.0 }, motion::SNAP));
        let line = move |list: Prop<Vec<SharedString>>| move || list.with(|l| l.get(index.get()).cloned().unwrap_or_default());
        let (hint_text, meta_text) = (line(props.hints), line(props.meta));
        let mark = state_transition(view())
            .size(move || ring(size.get()).0)
            .flex_shrink(0.0)
            .items_center()
            .justify_center()
            .rounded(radius::FULL)
            .border(stroke::BORDER)
            .border_color(move || if on() { color::primary() } else { color::input() })
            .bg(raised)
            .shadow(shadow::XS)
            .style_when(move || !card(), |s| s.group_focus_visible(ringed))
            .child(view().size(move || ring(size.get()).0 / 2.0).rounded(radius::FULL).bg(color::primary).bind_transform(TransformKind::Scale, &lit));
        let title = view().h(move || ring(size.get()).1.line_height).justify_center().child(
            text(label)
                .number_of_lines(1)
                .font_family(text::LABEL.font)
                .font_weight(FontWeight(text::LABEL.weight))
                .text_size(move || ring(size.get()).1.size)
                .line_height(move || ring(size.get()).1.line_height)
                .text_color(color::foreground),
        );
        let words = view().flex_1().gap(space::S0_5).child(title).child(dynamic(move || {
            let words = hint_text();
            (!words.is_empty()).then(|| hint(text(words)))
        }));
        let meta = dynamic(move || {
            let words = meta_text();
            (card() && !words.is_empty()).then(|| typeset(text(words).number_of_lines(1), text::CAPTION).tabular_nums().text_color(color::muted_foreground))
        });
        let frame = nsh_base::radio()
            .checked(move || on())
            .disabled(disabled)
            .accessibility_label(move || Some(label.get()))
            .on_change(move |_: &bool| {
                let at = index.get_untracked() as u32;
                chosen.set(at);
                cx.emit(RadioGroupEvent::Change(at));
            })
            .group()
            .flex_row()
            .items_start()
            .gap(space::S2)
            .min_h(tall)
            .hit_slop(move || touch_slop(nsh_core::Size::new(size::TOUCH_MIN, tall())))
            .flex_shrink(1.0)
            .w(move || if card() { Length::Auto } else { Length::from(relative(1.0)) })
            .disabled_style(dimmed)
            .style_when(card, move |s| {
                s.flex_grow(1.0)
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
            .child(view().h(move || ring(size.get()).1.line_height).justify_center().child(mark))
            .child(words)
            .child(meta);
        state_transition(frame)
    };
    view().gap(space::S3).flex_shrink(1.0).min_h(auto()).child(caption(text(props.label).number_of_lines(1))).child(
        nsh_base::radio_group()
            .accessibility_label(move || Some(props.label.get()))
            .flex_row()
            .flex_wrap()
            .gap(space::S3)
            .child(each(choices(props.items), |c: &(usize, SharedString)| c.1.clone(), option)),
    )
}
