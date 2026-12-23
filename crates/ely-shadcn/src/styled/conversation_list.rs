//! 0272 ConversationList: the inbox of conversations, a search line on top, pinned ones first, unread counts in vermilion (reference image 6 agent roster, image 9 console rows).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    BadgeVariant, IconGlyph, IconVariant, Size, badge, icon,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        avatar::{AvatarVariant, avatar},
        text::typeset,
        text_field::field_box,
    },
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of a [`ConversationList`]; `rows` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ConversationListVariant {
    /// Avatar, name, time and the last message on two lines.
    #[default]
    Rows,
    /// One line per conversation: a square mark, the name and the time.
    Dense,
}

/// The props of [`ConversationList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ConversationListProps {
    /// What screen readers call the list.
    pub label: Prop<SharedString>,
    /// Each conversation's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each conversation's last message.
    #[prop(default)]
    pub previews: Prop<Vec<SharedString>>,
    /// Each conversation's last time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each conversation's unread count; 0 shows none.
    #[prop(default)]
    pub unread: Prop<Vec<u32>>,
    /// Each conversation's marks: 1 pinned, 2 muted, 3 both.
    #[prop(default)]
    pub marks: Prop<Vec<u32>>,
    /// The words: search placeholder, pinned heading, muted, unread (`{n}`), no match.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ConversationListVariant>,
}

/// What a [`ConversationList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConversationListEvent {
    /// A conversation was opened: its index in `names`.
    #[args(index)]
    Select(u32),
}

/// A conversation list: the search filters as you type, unread counts pop in, and the opened row turns ink while a vermilion bar grows down its edge.
#[component]
pub fn ConversationList(props: ConversationListProps, cx: Scope<ConversationListEvent>) -> impl IntoElement {
    let dense = move || props.variant.get() == ConversationListVariant::Dense;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let (query, chosen) = (signal(String::new()), signal(None::<usize>));
    let name = move |i: usize| props.names.with(|n| n.get(i).cloned().unwrap_or_default());
    let preview = move |i: usize| props.previews.with(|p| p.get(i).cloned().unwrap_or_default());
    let mark = move |i: usize| props.marks.with(|m| m.get(i).copied().unwrap_or(0));
    let unread = move |i: usize| props.unread.with(|u| u.get(i).copied().unwrap_or(0));
    let shown = move |pinned: bool| {
        let q = query.get().to_lowercase();
        (0..props.names.with(Vec::len)).filter(|&i| (mark(i) & 1 == 1) == pinned && (q.is_empty() || name(i).to_lowercase().contains(&q) || preview(i).to_lowercase().contains(&q))).collect::<Vec<_>>()
    };
    let row = move |i: usize| {
        let here = move || chosen.get() == Some(i);
        let muted = move || mark(i) & 2 == 2;
        let (bar, pop) = (animated_value(0.0), animated_value(if unread(i) > 0 { 1.0 } else { 0.0 }));
        effect(move || animate(&bar, if here() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
        effect(move || {
            if unread(i) > 0 && !reduce_motion() {
                pop.keyframes([Keyframe::new(0.6), Keyframe::new(1.2), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
            }
        });
        let said = move || {
            let mut parts = vec![name(i).to_string(), preview(i).to_string(), props.times.with(|t| t.get(i).cloned().unwrap_or_default()).to_string()];
            if unread(i) > 0 {
                parts.push(word(3).replace("{n}", &unread(i).to_string()));
            }
            if muted() {
                parts.push(word(2).to_string());
            }
            parts.retain(|p| !p.is_empty());
            parts.join(", ")
        };
        let ink = move || if here() { color::inverse_foreground() } else { color::foreground() };
        let faint = move || if here() { color::inverse_line() } else { color::muted_foreground() };
        let lines = view()
            .flex_1()
            .min_w(space::S0)
            .gap(space::S0)
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .child(typeset(text(move || name(i)), text::LABEL).uppercase().flex_1().number_of_lines(1).text_color(ink))
                    .child(when(muted, move || view().text_color(faint).child(icon().glyph(IconGlyph::MicOff).variant(IconVariant::Muted).size(Size::Small))))
                    .child(typeset(text(move || props.times.with(|t| t.get(i).cloned().unwrap_or_default())), text::MICRO).uppercase().text_color(faint)),
            )
            .child(when(move || !dense(), move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .child(typeset(text(move || preview(i)), text::BODY).flex_1().number_of_lines(1).text_color(faint))
                    .child(when(move || unread(i) > 0, move || view().bind_transform(TransformKind::Scale, &pop).child(badge().label(move || SharedString::from(unread(i).to_string())).variant(move || if muted() { BadgeVariant::Outline } else { BadgeVariant::Accent }).size(Size::Small))))
            }));
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(SharedString::from(said())))
            .selected(here)
            .on_press(move || {
                chosen.set(Some(i));
                cx.emit(ConversationListEvent::Select(i as u32));
            })
            .relative()
            .flex_row()
            .items_center()
            .gap(space::S3)
            .min_h(move || touch_height(if dense() { size::CONTROL } else { space::S9 + space::S3 }))
            .px(space::S3)
            .py(space::S2)
            .border_b(stroke::HAIRLINE)
            .border_color(color::border)
            .bg(move || if here() { color::inverse() } else { AdaptiveColor::TRANSPARENT })
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.border_color(color::ring))
            .child(view().absolute().left(space::S0).top(space::S0).bottom(space::S0).w(stroke::BORDER * 2.0).bg(color::accent).origin_top().bind_transform(TransformKind::ScaleY, &bar))
            .child(dynamic(move || {
                if dense() {
                    view().size(space::S2).bg(move || if unread(i) > 0 { color::accent() } else { color::border() }).into_element()
                } else {
                    avatar().name(move || name(i)).variant(AvatarVariant::Square).size(Size::Default).into_element()
                }
            }))
            .child(lines)
    };
    let section = move |pinned: bool| {
        dynamic(move || {
            let rows = shown(pinned);
            (!rows.is_empty()).then(|| {
                view()
                    .child(when(move || pinned, move || typeset(text(move || word(1)), text::MICRO).uppercase().px(space::S3).py(space::S1).bg(color::muted).text_color(color::muted_foreground)))
                    .children(rows.into_iter().map(row).collect::<Vec<_>>())
            })
        })
    };
    let search = field_box(view(), Prop::from(Size::Default), Prop::from(false), Prop::from(false))
        .m(space::S2)
        .h(touch_height(size::CONTROL))
        .child(icon().glyph(IconGlyph::Search).variant(IconVariant::Muted).size(Size::Small))
        .child(
            nsh_base::input()
                .value(query)
                .label(move || word(0).to_string())
                .placeholder(move || word(0).to_string())
                .on_change(move |t: &str| query.set(t.to_string()))
                .flex_1()
                .min_w(space::S0)
                .font_family(text::BODY.font)
                .font_weight(FontWeight(text::BODY.weight))
                .text_size(text::BODY.size)
                .text_color(color::card_foreground)
                .placeholder_color(move || nsh_core::prelude::color(color::muted_foreground()))
                .caret_color(move || nsh_core::prelude::color(color::ring())),
        );
    view()
        .w_full()
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .child(search)
        .child(
            view()
                .accessible(true)
                .role(AccessibilityRole::List)
                .label(props.label)
                .border_t(stroke::BORDER)
                .border_color(color::foreground)
                .child(section(true))
                .child(section(false))
                .child(when(move || shown(true).is_empty() && shown(false).is_empty(), move || typeset(text(move || word(4)), text::BODY).p(space::S4).text_center().text_color(color::muted_foreground))),
        )
}
