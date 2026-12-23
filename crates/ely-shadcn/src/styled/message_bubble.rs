//! 0270 MessageBubble: one message with its author, time and delivery ticks; incoming on card, outgoing in ink, system lines between rules (reference image 9 console lines, image 2 ink blocks).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconGlyph, Size, icon,
    motion::animate,
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`MessageBubble`]; `incoming` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MessageBubbleVariant {
    /// From someone else: a framed card on the left with a tab at its corner.
    #[default]
    Incoming,
    /// Sent from here: an ink block on the right with delivery ticks.
    Outgoing,
    /// A notice from the system: a chat glyph and the line, centered between hairlines.
    System,
}

/// The props of [`MessageBubble`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageBubbleProps {
    /// The message.
    pub text: Prop<SharedString>,
    /// Who wrote it, shown upper case; empty hides the line.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// When it was sent.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// The delivery words: sent, delivered, read.
    #[prop(default)]
    pub statuses: Prop<Vec<SharedString>>,
    /// The delivery of an outgoing message: 0 none, 1 sent, 2 delivered, 3 read.
    #[prop(default)]
    pub status: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<MessageBubbleVariant>,
    /// The type: body, label or input size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// A message bubble: it grows out of its tab as it arrives, the second tick slides in on delivery and both turn vermilion once read.
#[component]
pub fn MessageBubble(props: MessageBubbleProps) -> impl IntoElement {
    let outgoing = move || props.variant.get() == MessageBubbleVariant::Outgoing;
    let status = move || props.status.get().min(3);
    let word = move || props.statuses.with(|s| status().checked_sub(1).and_then(|i| s.get(i as usize).cloned()).unwrap_or_default());
    let style = move || match props.size.get() {
        Size::Small => text::LABEL,
        Size::Default => text::BODY,
        Size::Large => text::INPUT,
    };
    let said = move || {
        let mut parts = vec![props.author.get().to_string(), props.time.get().to_string()];
        parts.retain(|p| !p.is_empty());
        let head = parts.join(", ");
        let tail = if outgoing() { word().to_string() } else { String::new() };
        [head, props.text.get().to_string(), tail].into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(": ")
    };
    let grow = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
    animate(&grow, 1.0, motion::BASE, motion::OUT);
    let (second, read) = (animated_value(0.0), animated_value(0.0));
    effect(move || {
        animate(&second, if status() >= 2 { 1.0 } else { 0.0 }, motion::FAST, motion::OUT);
        animate(&read, if status() >= 3 { 1.0 } else { 0.0 }, motion::BASE, motion::OUT);
    });
    let ticks = move || {
        view()
            .flex_row()
            .items_center()
            .style_when(move || status() == 0, |s| s.hidden())
            .child(view().text_color(move || if status() >= 3 { color::inverse_accent() } else { color::inverse_foreground() }).child(icon().glyph(IconGlyph::Check).size(Size::Small)))
            .child(
                view()
                    .ml(-space::S2)
                    .text_color(move || if status() >= 3 { color::inverse_accent() } else { color::inverse_foreground() })
                    .bind_opacity(&second)
                    .bind_transform(TransformKind::TranslateX, &second.interpolate(&[0.0, 1.0], &[-space::S2.0, 0.0]))
                    .bind_transform(TransformKind::Scale, &read.interpolate(&[0.0, 0.5, 1.0], &[1.0, 1.3, 1.0]))
                    .child(icon().glyph(IconGlyph::Check).size(Size::Small)),
            )
    };
    let bubble = move || {
        view()
            .relative()
            .max_w(relative(0.8))
            .gap(space::S1)
            .px(space::S3)
            .py(space::S2)
            .rounded(radius::MICRO)
            .border(stroke::BORDER)
            .border_color(move || if outgoing() { color::inverse() } else { color::foreground() })
            .bg(move || if outgoing() { color::inverse() } else { color::card() })
            .style_when(outgoing, |s| s.origin_top_right())
            .style_when(move || !outgoing(), |s| s.origin_top_left())
            .bind_opacity(&grow)
            .bind_transform(TransformKind::Scale, &grow.interpolate(&[0.0, 1.0], &[0.9, 1.0]))
            .child(view().absolute().top(-stroke::BORDER).size(space::S2).bg(color::accent).style_when(outgoing, |s| s.right(-space::S2)).style_when(move || !outgoing(), |s| s.left(-space::S2)))
            .child(typeset(text(props.author), text::LABEL).uppercase().number_of_lines(1).text_color(move || if outgoing() { color::inverse_accent() } else { color::accent() }).style_when(move || props.author.with(|a| a.is_empty()), |s| s.hidden()))
            .child(typeset(text(props.text), style()).text_color(move || if outgoing() { color::inverse_foreground() } else { color::card_foreground() }))
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .justify_end()
                    .gap(space::S1)
                    .child(typeset(text(props.time), text::MICRO).uppercase().text_color(move || if outgoing() { color::inverse_line() } else { color::muted_foreground() }))
                    .child(when(outgoing, ticks)),
            )
    };
    let notice = move || {
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .w_full()
            .bind_opacity(&grow)
            .child(view().flex_1().h(stroke::HAIRLINE).bg(color::border))
            .child(view().text_color(color::muted_foreground).child(icon().glyph(IconGlyph::Chat).size(Size::Small)))
            .child(typeset(text(props.text), text::MICRO).flex_shrink(1.0).uppercase().text_center().text_color(color::muted_foreground))
            .child(view().flex_1().h(stroke::HAIRLINE).bg(color::border))
    };
    view()
        .w_full()
        .flex_row()
        .accessible(true)
        .label(said)
        .style_when(outgoing, |s| s.justify_end())
        .child(dynamic(move || if props.variant.get() == MessageBubbleVariant::System { notice().into_element() } else { bubble().into_element() }))
}
