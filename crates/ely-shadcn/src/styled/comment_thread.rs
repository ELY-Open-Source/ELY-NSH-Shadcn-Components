//! 0274 CommentThread: a review comment and its replies on a hairline rail, a reply box and a resolve key (reference image 2 DATA RECORD blocks, image 6 annotation leaders).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, Size, TextAreaVariant, button,
    motion::animate,
    styled::{
        avatar::{AvatarVariant, avatar},
        text::typeset,
        text_area::text_area,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`CommentThread`]; `thread` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CommentThreadVariant {
    /// A framed card: avatars, the replies on a rail, the reply box below.
    #[default]
    Thread,
    /// A margin note: no avatars, a vermilion leader on the left edge.
    Margin,
}

/// The props of [`CommentThread`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommentThreadProps {
    /// What screen readers call the thread.
    pub label: Prop<SharedString>,
    /// Each comment's author; the first opened the thread.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The comments, oldest first.
    #[prop(default)]
    pub comments: Prop<Vec<SharedString>>,
    /// Each comment's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The words: reply, resolve, resolved, reopen, the reply placeholder, the hidden count (`{n}`).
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

/// Replies shown before the rest fold behind a count.
const SHOWN: usize = 2;

/// A comment thread: replies past two fold behind a count that unrolls them, and resolving folds the whole thread under a RESOLVED stamp that lands with a slight turn.
#[component]
pub fn CommentThread(props: CommentThreadProps, cx: Scope<CommentThreadEvent>) -> impl IntoElement {
    let margin = move || props.variant.get() == CommentThreadVariant::Margin;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let (open_all, resolved, replying, draft) = (signal(false), signal(false), signal(false), signal(String::new()));
    let author = move |i: usize| props.authors.with(|a| a.get(i).cloned().unwrap_or_default());
    let count = move || props.comments.with(Vec::len);
    let hidden = move || if open_all.get() { 0 } else { count().saturating_sub(1 + SHOWN) };
    let (stamp, unroll) = (animated_value(0.0), animated_value(1.0));
    effect(move || animate(&stamp, if resolved.get() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let entry = move |i: usize| {
        let root = i == 0;
        view()
            .flex_row()
            .gap(space::S2)
            .py(space::S2)
            .accessible(true)
            .label(move || format!("{}, {}: {}", author(i), props.times.with(|t| t.get(i).cloned().unwrap_or_default()), props.comments.with(|c| c.get(i).cloned().unwrap_or_default())))
            .child(when(move || !margin(), move || avatar().name(move || author(i)).variant(AvatarVariant::Square).size(if root { Size::Default } else { Size::Small })))
            .child(
                view()
                    .flex_1()
                    .min_w(space::S0)
                    .gap(space::S1)
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap(space::S2)
                            .child(typeset(text(move || author(i)), text::LABEL).uppercase().number_of_lines(1).text_color(color::foreground))
                            .child(typeset(text(move || props.times.with(|t| t.get(i).cloned().unwrap_or_default())), text::MICRO).uppercase().text_color(color::muted_foreground)),
                    )
                    .child(typeset(text(move || props.comments.with(|c| c.get(i).cloned().unwrap_or_default())), text::BODY).text_color(color::card_foreground)),
            )
    };
    let replies = move || dynamic(move || {
        let total = count();
        let fold = hidden();
        view()
            .ml(move || if margin() { space::S0 } else { space::S4 })
            .pl(space::S3)
            .border_l(stroke::HAIRLINE)
            .border_color(color::border)
            .children((1..total).filter(move |&i| fold == 0 || i > fold).map(entry).collect::<Vec<_>>())
            .child(when(move || fold > 0, move || {
                button()
                    .label(Prop::bind(move || SharedString::from(word(5).replace("{n}", &hidden().to_string()))))
                    .variant(ButtonVariant::Link)
                    .size(Size::Small)
                    .on_press(move || {
                        unroll.set(0.0);
                        animate(&unroll, 1.0, motion::BASE, motion::OUT);
                        open_all.set(true);
                    })
            }))
            .bind_opacity(&unroll)
    });
    let send = move || {
        let reply = draft.get_untracked().trim().to_string();
        if reply.is_empty() {
            return;
        }
        draft.set(String::new());
        replying.set(false);
        cx.emit(CommentThreadEvent::Reply(reply));
    };
    let reply_box = move || {
        view()
            .gap(space::S2)
            .pt(space::S2)
            .child(text_area().label(Prop::bind(move || word(4))).value(Prop::bind(move || SharedString::from(draft.get()))).variant(TextAreaVariant::Grow).on_change(move |t: &String| draft.set(t.clone())))
            .child(view().flex_row().justify_end().child(button().label(Prop::bind(move || word(0))).variant(ButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || draft.with(|d| d.trim().is_empty()))).on_press(send)))
    };
    let keys = move || view()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .pt(space::S2)
        .border_t(stroke::HAIRLINE)
        .border_color(color::border)
        .child(when(move || !replying.get(), move || button().label(Prop::bind(move || word(0))).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || replying.set(true))))
        .child(view().flex_1())
        .child(button().label(Prop::bind(move || word(1))).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || {
            resolved.set(true);
            cx.emit(CommentThreadEvent::Resolve);
        }));
    let folded = move || {
        view()
            .flex_row()
            .items_center()
            .gap(space::S3)
            .child(
                typeset(text(move || word(2)), text::LABEL)
                    .uppercase()
                    .px(space::S2)
                    .py(space::S0)
                    .border(stroke::BORDER)
                    .border_color(color::accent)
                    .rounded(radius::MICRO)
                    .text_color(color::accent)
                    .bind_opacity(&stamp)
                    .bind_transform(TransformKind::Scale, &stamp.interpolate(&[0.0, 1.0], &[1.4, 1.0]))
                    .bind_transform(TransformKind::Rotate, &stamp.interpolate(&[0.0, 1.0], &[0.0, -0.06])),
            )
            .child(typeset(text(move || props.comments.with(|c| c.first().cloned().unwrap_or_default())), text::BODY).flex_1().number_of_lines(1).text_color(color::muted_foreground))
            .child(button().label(Prop::bind(move || word(3))).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || {
                resolved.set(false);
                cx.emit(CommentThreadEvent::Reopen);
            }))
    };
    view()
        .w_full()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .p(space::S3)
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .relative()
        .border_color(move || if resolved.get() { color::border() } else { color::foreground() })
        .child(when(margin, || view().absolute().left(-stroke::BORDER).top(-stroke::BORDER).bottom(-stroke::BORDER).w(stroke::BORDER * 2.0).bg(color::accent)))
        .bg(color::card)
        .child(dynamic(move || {
            if resolved.get() {
                folded().into_element()
            } else {
                view().child(entry(0)).child(replies()).child(when(move || replying.get(), reply_box)).child(keys()).into_element()
            }
        }))
}
