//! 0274 CommentThread: a review comment and its replies, with a field to reply and a button to resolve it.

use nsh_core::prelude::*;

use crate::{
    BadgeVariant, ButtonVariant, IconGlyph, Size, TextAreaVariant, badge, button,
    motion::animate,
    styled::{
        avatar::{avatar, metrics},
        look::{card, named},
        message_bubble::aside,
        text::{fill, typeset},
        text_area::text_area,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`CommentThread`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CommentThreadVariant {
    /// A card with everyone's avatar.
    #[default]
    Default,
    /// A note in a margin: a line at its left, no card and no avatars.
    Margin,
}

/// The props of [`CommentThread`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommentThreadProps {
    /// What screen readers call the thread.
    pub label: Prop<SharedString>,
    /// Each comment's author; the first one opened the thread.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The comments, oldest first.
    #[prop(default)]
    pub comments: Prop<Vec<SharedString>>,
    /// Each comment's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The words: reply, resolve, resolved, reopen, the reply field, and the button that shows the older replies (`{n}`). A button without its word is left out.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CommentThreadVariant>,
}

/// What a [`CommentThread`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommentThreadEvent {
    /// A reply was sent: its text.
    Reply(String),
    /// The thread was resolved.
    Resolve,
    /// The thread was opened again.
    Reopen,
}

/// How many replies show before the older ones fold.
const SHOWN: usize = 2;

/// Replies past the newest two fold behind their number; a resolved thread folds to its first comment.
#[component]
pub fn CommentThread(props: CommentThreadProps, cx: Scope<CommentThreadEvent>) -> impl IntoElement {
    let margin = move || props.variant.get() == CommentThreadVariant::Margin;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let (whole, resolved, replying, draft) = (signal(false), signal(false), signal(false), signal(String::new()));
    let author = move |i: usize| props.authors.with(|a| a.get(i).cloned().unwrap_or_default());
    let comment = move |i: usize| props.comments.with(|c| c.get(i).cloned().unwrap_or_default());
    let time = move |i: usize| props.times.with(|t| t.get(i).cloned().unwrap_or_default());
    let folded = move || if whole.get() { 0 } else { props.comments.with(Vec::len).saturating_sub(1 + SHOWN) };
    let unfold = animated_value(1.0);
    let entry = move |i: usize| {
        view()
            .flex_row()
            .gap(space::S3)
            .accessible(true)
            .label(move || format!("{}, {}: {}", author(i), time(i), comment(i)))
            .child(when(move || !margin(), move || avatar().name(move || author(i))))
            .child(
                view()
                    .flex_1()
                    .min_w(space::S0)
                    .gap(space::S0_5)
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap(space::S2)
                            .child(typeset(text(move || author(i)).number_of_lines(1), text::LABEL).flex_shrink(1.0).text_color(color::foreground))
                            .child(aside(text(move || time(i)).number_of_lines(1)).flex_shrink_0()),
                    )
                    .child(typeset(text(move || comment(i)), text::BODY).text_color(color::foreground)),
            )
    };
    // What stands under the comments starts where their words do.
    let indent = move || if margin() { space::S0 } else { metrics(Size::Default).0 + space::S3 };
    let older = move || {
        named(
            move || word(5),
            move || {
                view().flex_row().pl(indent).ml(-space::S3).child(
                    button().label(move || fill(&word(5), &[("n", &folded().to_string())])).variant(ButtonVariant::Ghost).size(Size::Small).on_press(move || {
                        unfold.set(0.0);
                        animate(&unfold, 1.0, motion::BASE, motion::OUT);
                        whole.set(true);
                    }),
                )
            },
        )
    };
    let comments = move || {
        dynamic(move || {
            let hidden = folded();
            view()
                .gap(space::S4)
                .child(entry(0))
                .child((hidden > 0).then(older))
                .child(view().gap(space::S4).bind_opacity(&unfold).children((1..props.comments.with(Vec::len)).filter(|i| hidden == 0 || *i > hidden).map(entry).collect::<Vec<_>>()))
        })
    };
    let send = move || {
        let reply = draft.get_untracked().trim().to_string();
        if reply.is_empty() {
            return;
        }
        draft.set(String::new());
        replying.set(false);
        cx.emit(CommentThreadEvent::Reply(reply));
    };
    let reply = move || {
        view()
            .gap(space::S2)
            .pl(indent)
            .child(text_area().label(Prop::bind(move || word(4))).value(Prop::bind(move || SharedString::from(draft.get()))).variant(TextAreaVariant::Grow).on_change(move |t: &String| draft.set(t.clone())))
            .child(view().flex_row().justify_end().child(named(move || word(0), move || button().label(move || word(0)).size(Size::Small).disabled(Prop::bind(move || draft.with(|d| d.trim().is_empty()))).on_press(send))))
    };
    let actions = move || {
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .pl(indent)
            .child(when(move || !replying.get(), move || named(move || word(0), move || button().icon(Some(IconGlyph::Reply)).label(move || word(0)).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || replying.set(true)))))
            .child(named(
                move || word(1),
                move || {
                    button().icon(Some(IconGlyph::Check)).label(move || word(1)).variant(ButtonVariant::Ghost).size(Size::Small).on_press(move || {
                        resolved.set(true);
                        cx.emit(CommentThreadEvent::Resolve);
                    })
                },
            ))
    };
    let closed = move || {
        view()
            .flex_row()
            .items_center()
            .gap(space::S3)
            .child(when(move || !word(2).is_empty(), move || badge().label(move || word(2)).variant(BadgeVariant::Secondary)))
            .child(typeset(text(move || comment(0)).number_of_lines(1), text::BODY).flex_1().text_color(color::muted_foreground))
            .child(named(
                move || word(3),
                move || {
                    button().label(move || word(3)).variant(ButtonVariant::Ghost).size(Size::Small).on_press(move || {
                        resolved.set(false);
                        cx.emit(CommentThreadEvent::Reopen);
                    })
                },
            ))
    };
    card(view())
        .w_full()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .p(space::S4)
        .style_when(margin, |s| s.py(space::S1).pl(space::S4).pr(space::S0).rounded(radius::NONE).border(space::S0).border_l(stroke::LINE).bg(AdaptiveColor::TRANSPARENT).shadow_none())
        .child(dynamic(move || {
            if resolved.get() {
                closed().into_element()
            } else {
                view().gap(space::S4).child(comments()).child(when(move || replying.get(), reply)).child(actions()).into_element()
            }
        }))
}