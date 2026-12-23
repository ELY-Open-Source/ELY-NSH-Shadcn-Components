//! 0031 RadioGroup: one option of a set, a ring whose dot snaps in (reference image 3 RADIO, image 7 mode cards).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text_field::caption,
    tokens::{TypeStyle, color, motion, radius, size, space, stroke, text},
};

/// The look of a [`RadioGroup`]; `list` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum RadioGroupVariant {
    /// Rings in a column, each with its hint under the label (image 3 RADIO).
    #[default]
    List,
    /// Alias 0032 RadioCard: framed cards side by side, a bar lighting across the chosen one (image 7 mode cards).
    Card,
}

/// The props of [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioGroupProps {
    /// The heading above the set, shown upper case; screen readers name the group by it.
    pub label: Prop<SharedString>,
    /// The options' labels, in order.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// A line under each option, in the same order; missing lines show nothing.
    #[prop(default)]
    pub hints: Prop<Vec<SharedString>>,
    /// A spec tag in each card's corner, in the same order (cards only).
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
    /// No choosing; drawn gray.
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

/// The ring's side and the label type at `size`.
pub(crate) fn ring(size: Size) -> (Points, TypeStyle) {
    match size {
        Size::Small => (space::S3, text::BODY),
        Size::Default => (size::ICON_SMALL, text::LABEL),
        Size::Large => (space::S5, text::INPUT),
    }
}

/// Body type in the muted color.
pub(crate) fn hint<E: Styled>(element: E) -> E {
    let body = text::BODY;
    element.font_family(body.font).text_size(body.size).line_height(body.line_height).text_color(color::muted_foreground)
}

/// A set the arrow keys move through and check, narrowing to the width given; the chosen dot or card bar animates in over `FAST`.
#[component]
pub fn RadioGroup(props: RadioGroupProps, cx: Scope<RadioGroupEvent>) -> impl IntoElement {
    let (variant, size, disabled) = (props.variant, props.size, props.disabled);
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let card = move || variant.get() == RadioGroupVariant::Card;
    let option = move |label: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let on = move || chosen.get() as usize == index.get();
        let lit = animated_value(0.0);
        effect(move || animate(&lit, if on() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
        let line = move |list: Prop<Vec<SharedString>>| move || list.with(|l| l.get(index.get()).cloned().unwrap_or_default());
        let (hint_text, meta_text) = (line(props.hints), line(props.meta));
        let ink = move || if disabled.get() { color::disabled() } else if on() { color::foreground() } else { color::input() };
        let mark = move || {
            view()
            .size(move || ring(size.get()).0)
            .flex_shrink(0.0)
            .items_center()
            .justify_center()
            .rounded(radius::PILL)
            .border(stroke::BORDER)
            .border_color(ink)
            .child(
                view()
                    .size(move || ring(size.get()).0 / 2.0)
                    .rounded(radius::PILL)
                    .bg(move || if disabled.get() { color::disabled() } else { color::accent() })
                    .bind_transform(TransformKind::Scale, &lit),
            )
        };
        let title = move || {
            let face = if card() { text::TITLE } else { ring(size.get()).1 };
            text(label)
                .number_of_lines(1)
                .font_family(face.font)
                .font_weight(FontWeight(face.weight))
                .text_size(face.size)
                .line_height(face.line_height)
                .uppercase()
                .text_color(move || if disabled.get() { color::disabled() } else { color::foreground() })
        };
        let body = dynamic(move || {
            if card() {
                view()
                    .gap(space::S2)
                    .p(space::S3)
                    .child(view().flex_row().items_center().gap(space::S2).child(mark()).child(view().flex_auto().child(title())).child(dynamic(
                        move || {
                            let tag = meta_text();
                            (!tag.is_empty()).then(|| {
                                let micro = text::MICRO;
                                text(tag)
                                    .px(space::S1)
                                    .border(stroke::HAIRLINE)
                                    .border_color(color::border)
                                    .font_family(micro.font)
                                    .text_size(micro.size)
                                    .line_height(micro.line_height)
                                    .text_color(color::muted_foreground)
                            })
                        },
                    )))
                    .child(hint(text(hint_text)))
                    .into_element()
            } else {
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .min_h(move || touch_height(size::CONTROL))
                    .child(mark())
                    .child(view().flex_shrink(1.0).gap(space::S0).child(title()).child(dynamic(move || {
                        let line = hint_text();
                        (!line.is_empty()).then(|| hint(text(line)))
                    })))
                    .into_element()
            }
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
            .rounded(move || if card() { radius::MICRO } else { radius::NONE })
            .border(move || if card() { stroke::BORDER } else { space::S0 })
            .border_color(move || if card() && on() { color::foreground() } else { color::border() })
            .bg(move || if card() { color::card() } else { color::background() })
            .overflow_hidden()
            .flex_grow(move || if card() { 1.0_f32 } else { 0.0 })
            .flex_shrink(1.0)
            .min_w(move || if card() { size::PANEL_HEADER * 4.0 } else { space::S0 })
            .w(move || if card() { Length::Auto } else { Length::from(relative(1.0)) })
            .hover(|s| s.border_color(color::foreground))
            .focus_visible(|s| s.border_color(color::ring))
            .child(dynamic(move || card().then(|| view().h(space::S1).bg(color::accent).origin_left().bind_transform(TransformKind::ScaleX, &lit))))
            .child(body);
        state_transition(frame)
    };
    view().gap(space::S2).flex_shrink(1.0).min_h(auto()).child(caption(text(props.label).number_of_lines(1))).child(
        nsh_base::radio_group()
            .accessibility_label(move || Some(props.label.get()))
            .flex_row()
            .flex_wrap()
            .gap(move || if card() { space::S3 } else { space::S1 })
            .child(each(props.items, SharedString::clone, option)),
    )
}
