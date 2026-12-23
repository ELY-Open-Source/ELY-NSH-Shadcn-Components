//! 0140 ConsentForm: the terms in a scroll box with a read gauge, a required and an optional box, accept and decline; accept wakes once the terms are read to the end and the required box is checked (reference image 7 scroll gauges, image 3 CHECKBOX).

use nsh_core::{ScrollbarSetting, TransformKind, prelude::*};

use crate::{
    ButtonVariant, button, checkbox,
    motion::animate,
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`ConsentForm`]; `sheet` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ConsentFormVariant {
    /// A framed card with a ruled title.
    #[default]
    Sheet,
    /// An ink title strip over the card.
    Ink,
}

/// The props of [`ConsentForm`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ConsentFormProps {
    /// The title, upper case; screen readers name the terms by it.
    pub title: Prop<SharedString>,
    /// The terms, one paragraph each.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// The required box's label.
    pub required: Prop<SharedString>,
    /// The optional box's label; empty shows none.
    #[prop(default)]
    pub optional: Prop<SharedString>,
    /// The accept key's label.
    pub accept: Prop<SharedString>,
    /// The decline key's label.
    pub decline: Prop<SharedString>,
    /// Shown until the terms are read to the end.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ConsentFormVariant>,
}

/// What a [`ConsentForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConsentFormEvent {
    /// Accept, with whether the optional box is checked.
    #[args(optional)]
    Accept(bool),
    /// Decline.
    Decline,
}

/// A consent sheet; the gauge beside the terms follows the scroll natively, the hint gives way once the end is reached.
#[component]
pub fn ConsentForm(props: ConsentFormProps, cx: Scope<ConsentFormEvent>) -> impl IntoElement {
    let ink = move || props.variant.get() == ConsentFormVariant::Ink;
    let (read, agreed, extra) = (signal(false), signal(false), signal(false));
    let (seen, whole) = (signal(0.0_f32), signal(0.0_f32));
    let offset = animated_value(0.0);
    let done = animated_value(0.0);
    effect(move || animate(&done, if read.get() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let tall = space::S9 * 3.0;
    let term = move |body: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        typeset(text(body), text::BODY)
            .py(space::S2)
            .border_t(move || if index.get() == 0 { space::S0 } else { stroke::HAIRLINE })
            .border_color(color::border)
            .text_color(color::card_foreground)
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.title)
        .w_full()
        .max_w(space::S9 * 7.0)
        .rounded(radius::MICRO)
        .border(stroke::HAIRLINE)
        .border_color(color::foreground)
        .bg(color::card)
        .overflow_hidden()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .h(size::PANEL_HEADER)
                .px(space::S4)
                .bg(move || if ink() { color::inverse() } else { AdaptiveColor::TRANSPARENT })
                .border_b(stroke::HAIRLINE)
                .border_color(color::foreground)
                .text_color(move || if ink() { color::inverse_foreground() } else { color::foreground() })
                .child(typeset(text(props.title).number_of_lines(1), text::LABEL).flex_grow(1.0))
                .child(typeset(text(move || format!("{:02}", props.terms.with(Vec::len))), text::MICRO)),
        )
        .child(
            view()
                .relative()
                .h(tall)
                .child(
                    scroll()
                        .accessible(true)
                        .label(props.title)
                        .size_full()
                        .scrollbar(ScrollbarSetting::Hidden)
                        .scroll_value(&offset)
                        .on_layout(move |b: &Bounds<Points>| seen.set(b.size.height.0))
                        .on_scroll(move |e: &ScrollEvent| {
                            let end = e.offset.y.0 + e.size.height.0 >= e.content_size.height.0 - space::S2.0;
                            if end && !read.get_untracked() {
                                read.set(true);
                            }
                        })
                        .child(view().px(space::S4).pr(space::S6).py(space::S2).on_layout(move |b: &Bounds<Points>| {
                            whole.set(b.size.height.0);
                            if b.size.height.0 <= seen.get_untracked() + space::S2.0 && !read.get_untracked() {
                                read.set(true);
                            }
                        }).child(each(props.terms, SharedString::clone, term))),
                )
                .child(dynamic(move || {
                    let travel = (whole.get() - seen.get()).max(1.0);
                    view()
                        .absolute()
                        .top(space::S2)
                        .bottom(space::S2)
                        .right(space::S2)
                        .w(space::S1)
                        .bg(color::muted)
                        .child(
                            view()
                                .size_full()
                                .bg(move || if read.get() { color::primary() } else { color::accent() })
                                .origin_top()
                                .bind_transform(TransformKind::ScaleY, &offset.interpolate(&[0.0, travel], &[0.0, 1.0])),
                        )
                })),
        )
        .child(
            view()
                .gap(space::S3)
                .p(space::S4)
                .border_t(stroke::HAIRLINE)
                .border_color(color::foreground)
                .child(
                    typeset(text(props.hint), text::BODY)
                        .text_color(color::muted_foreground)
                        .style_when(move || read.get(), |s| s.hidden())
                        .bind_opacity(&done.interpolate(&[0.0, 1.0], &[1.0, 0.0])),
                )
                .child(checkbox().label(props.required).checked(Prop::bind(move || agreed.get())).disabled(Prop::bind(move || !read.get())).on_change(move |on: &bool| agreed.set(*on)))
                .child(dynamic(move || {
                    (!props.optional.with(|o| o.is_empty())).then(|| checkbox().label(props.optional).checked(Prop::bind(move || extra.get())).on_change(move |on: &bool| extra.set(*on)))
                }))
                .child(
                    view()
                        .flex_row()
                        .justify_end()
                        .gap(space::S2)
                        .child(button().label(props.decline).variant(ButtonVariant::Quiet).on_press(move || cx.emit(ConsentFormEvent::Decline)))
                        .child(
                            button()
                                .label(props.accept)
                                .variant(ButtonVariant::Primary)
                                .disabled(Prop::bind(move || !(read.get() && agreed.get())))
                                .on_press(move || cx.emit(ConsentFormEvent::Accept(extra.get_untracked()))),
                        ),
                ),
        )
}
