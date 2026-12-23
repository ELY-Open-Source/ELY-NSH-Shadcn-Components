//! 0152 Feed: a stream of posts under author plates, a new-posts key that drops in, more on request (reference image 6 activity log, image 2 channel badges).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, Size, button,
    motion::animate,
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`Feed`]; `stream` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FeedVariant {
    /// Posts between hairlines on the page.
    #[default]
    Stream,
    /// Each post on a framed card.
    Cards,
}

/// The props of [`Feed`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FeedProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// Each post's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The posts, newest first.
    #[prop(default)]
    pub posts: Prop<Vec<SharedString>>,
    /// Each post's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The key under the posts that asks for older ones; empty shows none.
    #[prop(default)]
    pub more: Prop<SharedString>,
    /// The key over the posts while some wait; `{n}` is `unread`.
    #[prop(default)]
    pub fresh: Prop<SharedString>,
    /// Posts waiting to be shown; 0 hides the key.
    #[prop(default)]
    pub unread: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FeedVariant>,
}

/// What a [`Feed`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FeedEvent {
    /// The new-posts key was pressed.
    Reveal,
    /// The more key was pressed.
    More,
}

/// The initials of `name`: the first letter of each word.
fn initials(name: &str) -> String {
    name.split_whitespace().filter_map(|w| w.chars().find(|c| c.is_alphanumeric())).take(2).collect()
}

/// A feed: posts slide in one after another as they arrive, the new-posts key drops from the top.
#[component]
pub fn Feed(props: FeedProps, cx: Scope<FeedEvent>) -> impl IntoElement {
    let cards = move || props.variant.get() == FeedVariant::Cards;
    let waiting = move || props.unread.get() > 0;
    let drop = animated_value(if waiting() { 1.0 } else { 0.0 });
    effect(move || animate(&drop, if waiting() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let post = move |body: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let author = move || props.authors.with(|a| a.get(index.get()).cloned().unwrap_or_default());
        let time = move || props.times.with(|t| t.get(index.get()).cloned().unwrap_or_default());
        let shown = animated_value(0.0);
        if reduce_motion() {
            shown.set(1.0);
        } else {
            shown.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).delay(motion::FAST * index.get_untracked() as f32).easing(motion::OUT));
        }
        view()
            .accessible(true)
            .label(move || format!("{}, {}: {}", author(), time(), body.get()))
            .flex_row()
            .gap(space::S3)
            .p(space::S3)
            .rounded(move || if cards() { radius::MICRO } else { radius::NONE })
            .border(move || if cards() { stroke::BORDER } else { space::S0 })
            .border_b(move || if cards() { stroke::BORDER } else { stroke::HAIRLINE })
            .border_color(move || if cards() { color::foreground() } else { color::border() })
            .bg(color::card)
            .bind_opacity(&shown)
            .bind_transform(TransformKind::TranslateY, &shown.interpolate(&[0.0, 1.0], &[space::S3.0, 0.0]))
            .child(
                view()
                    .size(size::CONTROL)
                    .items_center()
                    .justify_center()
                    .rounded(radius::KEY)
                    .bg(color::foreground)
                    .child(typeset(text(move || initials(&author())), text::LABEL).text_color(color::background)),
            )
            .child(
                view()
                    .flex_1()
                    .min_w(space::S0)
                    .gap(space::S1)
                    .child(
                        view()
                            .flex_row()
                            .justify_between()
                            .gap(space::S2)
                            .child(typeset(text(author), text::LABEL).uppercase().number_of_lines(1).text_color(color::foreground))
                            .child(typeset(text(time), text::MICRO).uppercase().text_color(color::muted_foreground)),
                    )
                    .child(typeset(text(body), text::BODY).text_color(color::foreground)),
            )
    };
    view()
        .w_full()
        .gap(move || if cards() { space::S2 } else { space::S0 })
        .child(
            view()
                .items_center()
                .pb(space::S2)
                .bind_opacity(&drop)
                .bind_transform(TransformKind::TranslateY, &drop.interpolate(&[0.0, 1.0], &[-space::S3.0, 0.0]))
                .style_when(move || !waiting(), |s| s.hidden())
                .child(
                    button()
                        .label(Prop::bind(move || SharedString::from(props.fresh.with(|f| f.replace("{n}", &props.unread.get().to_string())))))
                        .variant(ButtonVariant::Accent)
                        .size(Size::Small)
                        .on_press(move || cx.emit(FeedEvent::Reveal)),
                ),
        )
        .child(view().accessible(true).role(AccessibilityRole::List).label(props.label).gap(move || if cards() { space::S2 } else { space::S0 }).child(each(props.posts, SharedString::clone, post)))
        .child(dynamic(move || {
            (!props.more.with(|m| m.is_empty())).then(|| view().items_center().pt(space::S3).child(button().label(props.more).variant(ButtonVariant::Outline).on_press(move || cx.emit(FeedEvent::More))))
        }))
}
