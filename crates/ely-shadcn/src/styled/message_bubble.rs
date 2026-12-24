//! 0270 MessageBubble: one message with its author, its time and how far it got; words between two rules for what the system says.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconGlyph, Size, icon,
    motion::animate,
    styled::{
        look::says,
        text::{resized, typeset},
    },
    tokens::{TypeStyle, color, motion, radius, space, stroke, text},
};

/// The look of a [`MessageBubble`]; `incoming` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MessageBubbleVariant {
    /// From someone else: on the left, on a quiet fill.
    #[default]
    Incoming,
    /// Sent from here: on the right, in the primary color, with its delivery beside it.
    Outgoing,
    /// A notice from the system: its words between two rules.
    System,
}

/// The props of [`MessageBubble`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageBubbleProps {
    /// The message.
    pub text: Prop<SharedString>,
    /// Who wrote it, over the bubble; empty shows no one.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// When it was sent, beside the bubble.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// What screen readers say for each step of the delivery: sent, delivered, read.
    #[prop(default)]
    pub statuses: Prop<Vec<SharedString>>,
    /// How far an outgoing message got: 0 nowhere yet, 1 sent (a check), 2 delivered (two), 3 read (a check in a circle).
    #[prop(default)]
    pub status: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<MessageBubbleVariant>,
    /// The type of the message: 14, 12 or 16 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// How much of its row a message takes at most, with its time.
const SHARE: f32 = 0.88;

/// How small a message is as it arrives.
const AWAY: f32 = 0.95;

/// The quiet type of what stands around a message.
pub(crate) fn aside<E: Styled>(element: E) -> E {
    typeset(element, TypeStyle { weight: text::LABEL.weight, ..text::CAPTION }).text_color(color::muted_foreground)
}

/// The `parts` that say something, `between` them.
pub(crate) fn joined(parts: &[SharedString], between: &str) -> SharedString {
    parts.iter().filter(|p| says(p)).map(|p| p.as_ref()).collect::<Vec<&str>>().join(between).into()
}

/// `words` between two rules.
pub(crate) fn marker(words: Prop<SharedString>) -> View {
    let rule = || view().flex_1().min_w(space::S4).h(stroke::BORDER).bg(color::border);
    view().w_full().flex_row().items_center().gap(space::S3).child(rule()).child(aside(text(words)).flex_shrink(1.0).text_center()).child(rule())
}

/// A message; it grows out of its side as it arrives.
#[component]
pub fn MessageBubble(props: MessageBubbleProps) -> impl IntoElement {
    let outgoing = move || props.variant.get() == MessageBubbleVariant::Outgoing;
    let status = move || if outgoing() { props.status.get().min(3) } else { 0 };
    let word = move || props.statuses.with(|s| status().checked_sub(1).and_then(|i| s.get(i as usize).cloned()).unwrap_or_default());
    let style = move || match props.size.get() {
        Size::Small => text::CAPTION,
        Size::Default => text::BODY,
        Size::Large => TypeStyle { weight: text::BODY.weight, ..text::TITLE },
    };
    let said = move || joined(&[joined(&[props.author.get(), props.time.get()], ", "), props.text.get(), word()], ": ");
    let grow = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
    animate(&grow, 1.0, motion::BASE, motion::OUT);
    let delivery = move || {
        let check = |glyph| icon().glyph(glyph).size(Size::Small);
        match status() {
            0 => None,
            1 => Some(view().child(check(IconGlyph::Check))),
            2 => Some(view().flex_row().child(check(IconGlyph::Check)).child(view().ml(-space::S2_5).child(check(IconGlyph::Check)))),
            _ => Some(view().child(check(IconGlyph::Success))),
        }
    };
    let timed = move || props.time.with(|t| says(t));
    let bubble = move || {
        let body = view()
            .flex_shrink(1.0)
            .min_w(space::S0)
            .px(space::S3)
            .py(space::S2)
            .rounded(radius::XL)
            .bg(move || if outgoing() { color::primary() } else { color::secondary() })
            .child(resized(text(props.text), style).text_color(move || if outgoing() { color::primary_foreground() } else { color::secondary_foreground() }));
        let about = move || view().flex_shrink_0().max_w(relative(0.5)).flex_row().items_center().gap(space::S1).pb(space::S0_5).text_color(color::muted_foreground).child(when(timed, move || aside(text(props.time).number_of_lines(1)).flex_shrink(1.0).tabular_nums())).child(dynamic(delivery));
        view()
            .max_w(relative(SHARE))
            .gap(space::S1)
            .style_when(outgoing, |s| s.origin_top_right())
            .style_when(move || !outgoing(), |s| s.origin_top_left())
            .bind_opacity(&grow)
            .bind_transform(TransformKind::Scale, &grow.interpolate(&[0.0, 1.0], &[AWAY, 1.0]))
            .child(when(move || props.author.with(|a| says(a)), move || aside(text(props.author).number_of_lines(1)).px(space::S3)))
            .child(view().items_end().gap(space::S2).style_with(move |s| if outgoing() { s.flex_row_reverse() } else { s.flex_row() }).child(body).child(when(move || timed() || status() > 0, about)))
    };
    view()
        .w_full()
        .flex_row()
        .accessible(true)
        .label(said)
        .style_when(outgoing, |s| s.justify_end())
        .child(dynamic(move || if props.variant.get() == MessageBubbleVariant::System { marker(props.text).bind_opacity(&grow).into_element() } else { bubble().into_element() }))
}