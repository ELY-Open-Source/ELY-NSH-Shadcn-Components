//! 0269 ChatThread: a conversation that scrolls; own messages on the right, a button down to the newest while reading back.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, IconButtonVariant, IconGlyph, Size, button,
    motion::animate,
    styled::{
        avatar::{avatar, metrics},
        icon_button::icon_button,
        look::{card, named},
        message_bubble::{MessageBubbleVariant, aside, joined, marker, message_bubble},
        text::{fill, typeset},
    },
    tokens::{color, motion, opacity, radius, shadow, space, text},
};

/// The look of a [`ChatThread`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ChatThreadVariant {
    /// Bubbles, others' with their avatars on the left, own ones on the right.
    #[default]
    Default,
    /// One line for each message: its time, its author and its words.
    Compact,
}

/// The props of [`ChatThread`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChatThreadProps {
    /// What screen readers call the thread.
    pub label: Prop<SharedString>,
    /// Each message's author; an empty one makes a notice from the system.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The messages, oldest first.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// Each message's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The author whose messages are own ones.
    #[prop(default)]
    pub me: Prop<SharedString>,
    /// The words: the day over the messages, sent, delivered, read, how many are new (`{n}`), and what screen readers call the button to the newest, which is left out without words.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ChatThreadVariant>,
    /// The height: 448, 320 or 576 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The height at `size`.
fn height(size: Size) -> Points {
    match size {
        Size::Small => space::S16 * 5.0,
        Size::Default => space::S16 * 7.0,
        Size::Large => space::S16 * 9.0,
    }
}

/// The width of a time and of a name in the compact look.
const TIME: Points = space::S12;
const NAME: f32 = 7.0;

/// Who wrote message `i`, and whether it starts or ends a run by the same author.
#[derive(Clone, PartialEq)]
struct Place {
    author: SharedString,
    first: bool,
    last: bool,
}

/// A thread that stays at its newest message; read back, and new ones are counted on the button that leads down.
#[component]
pub fn ChatThread(props: ChatThreadProps) -> impl IntoElement {
    let compact = move || props.variant.get() == ChatThreadVariant::Compact;
    // Beside each other where there is room, else the name stands over the words.
    let roomy = || horizontal_size_class() != SizeClass::Compact;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let time = move |i: usize| props.times.with(|t| t.get(i).cloned().unwrap_or_default());
    let count = move || props.messages.with(Vec::len);
    let (rows, placed) = (element_ref(), signal(false));
    let (at_foot, unseen, seen) = (signal(true), signal(0usize), signal(props.messages.with_untracked(Vec::len)));
    effect(move || {
        let now = count();
        let before = seen.get_untracked();
        seen.set(now);
        if now < before {
            unseen.set(unseen.get_untracked().min(now));
        }
        if now <= before {
            return;
        }
        if at_foot.get_untracked() {
            rows.scroll_to_end(!reduce_motion());
        } else {
            unseen.update(|n| *n += now - before);
        }
    });
    let jump = move || {
        unseen.set(0);
        rows.scroll_to_end(!reduce_motion());
    };
    let shown = animated_value(0.0);
    effect(move || animate(&shown, if at_foot.get() { 0.0 } else { 1.0 }, motion::BASE, motion::OUT));
    let last_own = computed(move || props.authors.with(|a| a.iter().take(count()).rposition(|x| !x.is_empty() && *x == props.me.get())));
    let line = move |index: ReadSignal<usize>, _: ReadSignal<usize>| {
        let i = index.get_untracked();
        let body = move || props.messages.with(|m| m.get(i).cloned().unwrap_or_default());
        let place = computed(move || {
            props.authors.with(|a| {
                let at = |i: usize| a.get(i).cloned().unwrap_or_default();
                Place { author: at(i), first: i == 0 || at(i - 1) != at(i), last: i + 1 >= count() || at(i + 1) != at(i) }
            })
        });
        let author = move || place.with(|p| p.author.clone());
        let own = move || place.with(|p| !p.author.is_empty() && p.author == props.me.get());
        let system = move || place.with(|p| p.author.is_empty());
        let bubble = move || {
            let message = message_bubble()
                .text(body)
                .author(move || if own() || !place.with(|p| p.first) { SharedString::default() } else { author() })
                .time(move || time(i))
                .statuses(move || vec![word(1), word(2), word(3)])
                .status(move || if last_own.get() == Some(i) { 2u32 } else { 3 })
                .variant(move || if system() { MessageBubbleVariant::System } else if own() { MessageBubbleVariant::Outgoing } else { MessageBubbleVariant::Incoming });
            let side = metrics(Size::Default).0;
            view()
                .flex_row()
                .items_end()
                .gap(space::S2)
                .pt(move || if place.with(|p| p.first) { space::S5 } else { space::S1 })
                .child(when(move || !own() && !system(), move || view().w(side).accessibility_elements_hidden(true).child(when(move || place.with(|p| p.last), move || avatar().name(author)))))
                .child(view().flex_1().min_w(space::S0).child(message))
        };
        let row = move || {
            view()
                .flex_row()
                .gap(space::S3)
                .px(space::S2)
                .py(space::S1)
                .rounded(radius::SM)
                .hover(|s| s.bg(|| color::muted().opacity(opacity::VEIL)))
                .accessible(true)
                .label(move || joined(&[joined(&[time(i), author()], " "), body()], ": "))
                .child(aside(text(move || time(i)).number_of_lines(1)).tabular_nums().line_height(text::BODY.line_height).min_w(TIME).flex_shrink_0())
                .child(
                    view()
                        .flex_1()
                        .min_w(space::S0)
                        .style_when(roomy, |s| s.flex_row().gap(space::S3))
                        .child(when(move || roomy() || !system(), move || typeset(text(author).number_of_lines(1), text::LABEL).style_when(roomy, |s| s.w(space::S16 / 4.0 * NAME)).flex_shrink_0().text_color(color::foreground)))
                        .child(typeset(text(body), text::BODY).style_when(roomy, |s| s.flex_1()).text_color(move || if system() { color::muted_foreground() } else { color::foreground() })),
                )
        };
        dynamic(move || if compact() { row().into_element() } else { bubble().into_element() })
    };
    card(view())
        .relative()
        .w_full()
        .h(move || height(props.size.get()))
        .overflow_hidden()
        .child(
            scroll()
                .element_ref(&rows)
                .flex_1()
                .on_scroll(move |e: &ScrollEvent| {
                    let foot = e.offset.y.0 + e.size.height.0 >= e.content_size.height.0 - space::S8.0;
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
                .child(
                    view()
                        .p(space::S4)
                        .accessible(true)
                        .role(AccessibilityRole::List)
                        .label(props.label)
                        .child(when(move || !word(0).is_empty(), move || marker(Prop::bind(move || word(0))).pb(space::S1)))
                        .child(each(move || (0..count()).collect::<Vec<_>>(), |i: &usize| *i, line)),
                ),
        )
        .child(
            view()
                .absolute()
                .bottom(space::S3)
                .left(space::S0)
                .right(space::S0)
                .items_center()
                .pointer_events(PointerEvents::BoxNone)
                .child(when(
                    move || !at_foot.get(),
                    move || {
                        let label = move || if unseen.get() > 0 { fill(&word(4), &[("n", &unseen.get().to_string())]) } else { SharedString::default() };
                        view().bind_opacity(&shown).bind_transform(TransformKind::TranslateY, &shown.interpolate(&[0.0, 1.0], &[space::S2.0, 0.0])).child(dynamic(move || {
                            if label().is_empty() {
                                named(move || word(5), move || icon_button().glyph(IconGlyph::ChevronDown).label(move || word(5)).variant(IconButtonVariant::Outline).size(Size::Small).rounded(|| radius::FULL).style_when(|| true, |s| s.shadow(shadow::MD)).on_press(jump))
                            } else {
                                button().icon(Some(IconGlyph::ChevronDown)).label(label).variant(ButtonVariant::Outline).size(Size::Small).rounded(|| radius::FULL).style_when(|| true, |s| s.shadow(shadow::MD)).on_press(jump).into_element()
                            }
                        }))
                    },
                )),
        )
}