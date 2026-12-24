//! 0124 FormSection: a part of a long form that folds under its heading.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        look::{self, ringed, says, turn},
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`FormSection`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FormSectionVariant {
    /// On the page, a rule under each section.
    #[default]
    Default,
    /// A card of its own.
    Card,
}

/// The props of [`FormSection`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormSectionProps {
    /// The heading.
    pub title: Prop<SharedString>,
    /// A line under the heading; empty shows none.
    #[prop(default)]
    pub description: Prop<SharedString>,
    /// A number before the heading, such as `1`; empty shows none.
    #[prop(default)]
    pub index: Prop<SharedString>,
    /// Open; the section keeps what was pressed until the app sets another value.
    #[prop(default)]
    pub expanded: Prop<bool>,
    /// What screen readers say for the heading while it is folded, `{name}` the title; empty says the title alone.
    pub expand: Prop<SharedString>,
    /// What screen readers say for the heading while it is open, `{name}` the title; empty says the title alone.
    pub collapse: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FormSectionVariant>,
    /// The fields, 24 pt apart; they keep what was typed while folded.
    pub children: Prop<Children>,
}

/// What a [`FormSection`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FormSectionEvent {
    /// The heading was pressed: open or not.
    #[args(expanded)]
    Toggle(bool),
}

/// The heading is a button over the fields; they fade in from under it as the section opens.
#[component]
pub fn FormSection(props: FormSectionProps, cx: Scope<FormSectionEvent>) -> impl IntoElement {
    let card = move || props.variant.get() == FormSectionVariant::Card;
    let open = signal(props.expanded.get_untracked());
    effect(move || open.set(props.expanded.get()));
    let shown = animated_value(if open.get_untracked() { 1.0 } else { 0.0 });
    effect(move || {
        if open.get() {
            animate(&shown, 1.0, motion::BASE, motion::OUT);
        } else {
            shown.set(0.0);
        }
    });
    let line = text::LABEL.line_height;
    let title = typeset(text(props.title), text::LABEL)
        .underline()
        .underline_offset(space::S1)
        .text_decoration_color(AdaptiveColor::TRANSPARENT)
        .group_hover(|s| s.text_decoration_color(color::foreground))
        .text_color(color::foreground);
    let header = nsh_base::button()
        .expanded(move || Some(open.get()))
        .accessibility_label(move || {
            let (words, title) = (if open.get() { props.collapse.get() } else { props.expand.get() }, props.title.get());
            Some(if says(&words) { SharedString::from(words.replace("{name}", &title)) } else { title })
        })
        .on_press(move || {
            let next = !open.get_untracked();
            open.set(next);
            cx.emit(FormSectionEvent::Toggle(next));
        })
        .group()
        .flex_row()
        .items_start()
        .gap(space::S3)
        .min_h(touch_height(size::HEADER))
        .py(space::S4)
        .rounded(radius::MD)
        .border(stroke::BORDER)
        .border_color(AdaptiveColor::TRANSPARENT)
        .style_when(card, |s| s.px(space::S6).rounded(radius::XL))
        .focus_visible(ringed)
        .child(dynamic(move || props.index.with(|i| says(i)).then(|| typeset(text(props.index).number_of_lines(1), text::LABEL).max_w(relative(0.5)).tabular_nums().text_color(color::muted_foreground))))
        .child(
            view()
                .flex_1()
                .min_w(space::S0)
                .gap(space::S0_5)
                .child(title)
                .child(dynamic(move || props.description.with(|d| says(d)).then(|| typeset(text(props.description), text::BODY).text_color(color::muted_foreground)))),
        )
        .child(view().h(line).justify_center().child(turn(view(), open).child(icon().glyph(IconGlyph::ChevronDown).variant(IconVariant::Muted).size(Size::Small))));
    let body = view()
        .gap(space::S6)
        .pt(space::S2)
        .pb(space::S6)
        .style_when(card, |s| s.px(space::S6))
        .style_when(move || !open.get(), |s| s.hidden())
        .bind_opacity(&shown)
        .bind_transform(TransformKind::TranslateY, &shown.interpolate(&[0.0, 1.0], &[-space::S1.0, 0.0]))
        .child(props.children);
    look::card(view())
        .w_full()
        .style_when(
            move || !card(),
            |s| s.rounded(radius::NONE).border(space::S0).border_b(stroke::BORDER).bg(AdaptiveColor::TRANSPARENT).shadow_none(),
        )
        .child(state_transition(header))
        .child(body)
}
