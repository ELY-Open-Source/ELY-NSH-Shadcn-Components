//! 0269 ChatThread: a scrolling conversation under a day rule; own messages on the right, a new-messages pill while reading back (reference image 9 console log, image 6 operator panels).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, IconGlyph, IconButtonVariant, Size, button,
    motion::animate,
    styled::{
        icon_button::icon_button,
        message_bubble::{MessageBubbleVariant, message_bubble},
        text::typeset,
    },
    tokens::{color, motion, space, stroke, text},
};

/// The look of a [`ChatThread`]; `bubbles` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ChatThreadVariant {
    /// Message bubbles, own ones in ink on the right.
    #[default]
    Bubbles,
    /// Console lines: time, author and text in a mono column.
    Log,
}

/// The props of [`ChatThread`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChatThreadProps {
    /// What screen readers call the thread.
    pub label: Prop<SharedString>,
    /// Each message's author; an empty one makes a system line.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The messages, oldest first.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// Each message's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The author whose messages are this side's own.
    #[prop(default)]
    pub me: Prop<SharedString>,
    /// The words: the day rule, sent, delivered, read, the new pill (`{n}`), the jump key.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ChatThreadVariant>,
    /// The thread's height: 448, 320 or 576 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The thread height at `size`.
fn height(size: Size) -> Points {
    match size {
        Size::Small => space::S9 * 5.0,
        Size::Default => space::S9 * 7.0,
        Size::Large => space::S9 * 9.0,
    }
}

/// A chat thread: new messages grow in at the foot while it sits there; read back and they gather in a vermilion pill that drops from the foot and carries you down.
#[component]
pub fn ChatThread(props: ChatThreadProps) -> impl IntoElement {
    let log = move || props.variant.get() == ChatThreadVariant::Log;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let author = move |i: usize| props.authors.with(|a| a.get(i).cloned().unwrap_or_default());
    let time = move |i: usize| props.times.with(|t| t.get(i).cloned().unwrap_or_default());
    let (rows, placed) = (element_ref(), signal(false));
    let (at_foot, unseen, seen) = (signal(true), signal(0usize), signal(props.messages.with_untracked(Vec::len)));
    effect(move || {
        let count = props.messages.with(Vec::len);
        let before = seen.get_untracked();
        seen.set(count);
        if count <= before {
            return;
        }
        if at_foot.get_untracked() {
            rows.scroll_to_end(!reduce_motion());
        } else {
            unseen.update(|n| *n += count - before);
        }
    });
    let jump = move || {
        unseen.set(0);
        rows.scroll_to_end(!reduce_motion());
    };
    let pill = animated_value(0.0);
    effect(move || animate(&pill, if at_foot.get() { 0.0 } else { 1.0 }, motion::BASE, motion::OUT));
    let mine = move |i: usize| author(i) == props.me.get();
    let last_mine = move || props.authors.with(|a| a.iter().take(props.messages.with(Vec::len)).rposition(|x| *x == props.me.get()));
    let line = move |index: ReadSignal<usize>, _: ReadSignal<usize>| {
        let i = index.get_untracked();
        let body = move || props.messages.with(|m| m.get(i).cloned().unwrap_or_default());
        let follows = move || i > 0 && author(i) == author(i - 1);
        let system = move || author(i).is_empty();
        let bubble = move || {
            message_bubble()
                .text(body)
                .author(move || if follows() || mine(i) { SharedString::default() } else { author(i) })
                .time(move || time(i))
                .statuses(move || vec![word(1), word(2), word(3)])
                .status(move || if !mine(i) { 0u32 } else if last_mine() == Some(i) { 2 } else { 3 })
                .variant(move || if system() { MessageBubbleVariant::System } else if mine(i) { MessageBubbleVariant::Outgoing } else { MessageBubbleVariant::Incoming })
                .pt(move || if follows() { space::S1 } else { space::S3 })
        };
        let console = move || {
            view()
                .flex_row()
                .gap(space::S2)
                .py(space::S1)
                .accessible(true)
                .label(move || format!("{} {}: {}", time(i), author(i), body()))
                .child(typeset(text(move || time(i)), text::BODY).flex_shrink_0().text_color(color::muted_foreground))
                .child(typeset(text(move || if system() { SharedString::from("--") } else { author(i) }), text::LABEL).uppercase().number_of_lines(1).w(space::S9 + space::S2).flex_shrink_0().text_color(move || if mine(i) { color::accent() } else { color::foreground() }))
                .child(typeset(text(body), text::BODY).flex_1().text_color(move || if system() { color::muted_foreground() } else { color::foreground() }))
        };
        dynamic(move || if log() { console().into_element() } else { bubble().into_element() })
    };
    let day = view()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .py(space::S2)
        .child(view().flex_1().h(stroke::HAIRLINE).bg(color::border))
        .child(typeset(text(move || word(0)), text::MICRO).uppercase().px(space::S2).py(space::S0).border(stroke::HAIRLINE).border_color(color::border).text_color(color::muted_foreground))
        .child(view().flex_1().h(stroke::HAIRLINE).bg(color::border));
    view()
        .relative()
        .w_full()
        .h(move || height(props.size.get()))
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if log() { color::background() } else { color::card() })
        .overflow_hidden()
        .child(
            scroll()
                .element_ref(&rows)
                .flex_1()
                .on_scroll(move |e: &ScrollEvent| {
                    let foot = e.offset.y.0 + e.size.height.0 >= e.content_size.height.0 - space::S6.0;
                    if foot != at_foot.get_untracked() {
                        at_foot.set(foot);
                    }
                    if foot {
                        unseen.set(0);
                    }
                })
                .on_layout(move |_: &Bounds<Points>| {
                    if !placed.get_untracked() {
                        placed.set(true);
                        rows.scroll_to_end(false);
                    }
                })
                .child(view().px(space::S3).pb(space::S3).accessible(true).role(AccessibilityRole::List).label(props.label).child(day).child(each(move || (0..props.messages.with(Vec::len)).collect::<Vec<_>>(), |i: &usize| *i, line))),
        )
        .child(
            view()
                .absolute()
                .bottom(space::S3)
                .right(space::S3)
                .flex_row()
                .items_center()
                .gap(space::S2)
                .bind_opacity(&pill)
                .bind_transform(TransformKind::TranslateY, &pill.interpolate(&[0.0, 1.0], &[space::S4.0, 0.0]))
                .style_when(move || at_foot.get(), |s| s.pointer_events(PointerEvents::None))
                .child(when(move || unseen.get() > 0, move || button().label(Prop::bind(move || SharedString::from(word(4).replace("{n}", &unseen.get().to_string())))).variant(ButtonVariant::Accent).size(Size::Small).on_press(jump)))
                .child(icon_button().glyph(IconGlyph::ChevronDown).label(move || word(5)).variant(IconButtonVariant::Outline).size(Size::Small).on_press(jump)),
        )
}
