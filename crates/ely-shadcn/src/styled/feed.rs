//! 0152 Feed: posts under their authors on a thin rail, a button over them while newer ones wait, another for older ones.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, Size, button,
    motion::spring,
    styled::{
        data_table::TITLE,
        look::{appear, card},
        text::typeset,
    },
    tokens::{color, motion, radius, shadow, size, space, stroke, text},
};

/// The look of a [`Feed`]; `stream` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FeedVariant {
    /// The posts one under another, their authors joined by a rail.
    #[default]
    Stream,
    /// Each post on a card.
    Cards,
}

/// The props of [`Feed`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FeedProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// Each post's author; the initials stand in a circle beside it.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The posts, newest first.
    #[prop(default)]
    pub posts: Prop<Vec<SharedString>>,
    /// Each post's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The button under the posts that asks for older ones; empty shows none.
    #[prop(default)]
    pub more: Prop<SharedString>,
    /// The button over the posts while newer ones wait; `{n}` is `unread`.
    #[prop(default)]
    pub fresh: Prop<SharedString>,
    /// How many newer posts wait to be shown; 0 hides the button.
    #[prop(default)]
    pub unread: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FeedVariant>,
}

/// What a [`Feed`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FeedEvent {
    /// The button over the posts was pressed: show the newer ones.
    Reveal,
    /// The button under the posts was pressed: bring older ones.
    More,
}

/// The initials of `name`: the first letter of its first two words.
fn initials(name: &str) -> String {
    name.split_whitespace().filter_map(|w| w.chars().find(|c| c.is_alphanumeric())).take(2).collect()
}

/// A post that comes after the first ones fades in where it lands; the button for newer posts springs down over them.
#[component]
pub fn Feed(props: FeedProps, cx: Scope<FeedEvent>) -> impl IntoElement {
    let cards = move || props.variant.get() == FeedVariant::Cards;
    let waiting = move || props.unread.get() > 0 && !props.fresh.with(|f| f.is_empty());
    let drop = animated_value(if untracked(waiting) { 1.0 } else { 0.0 });
    effect(move || spring(&drop, if waiting() { 1.0 } else { 0.0 }, motion::SNAP));
    let settled = signal(false);
    effect(move || settled.set(true));
    let post = move |body: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let of = move |list: Prop<Vec<SharedString>>| list.with(|l| l.get(index.get()).cloned().unwrap_or_default());
        let (author, time) = (move || of(props.authors), move || of(props.times));
        let last = move || index.get() + 1 == props.posts.with(Vec::len);
        let face = view()
            .size(size::CONTROL_SMALL)
            .items_center()
            .justify_center()
            .rounded(radius::FULL)
            .bg(color::muted)
            .child(typeset(text(move || initials(&author())), TITLE).text_color(color::muted_foreground));
        let rail = view().flex_1().w(stroke::BORDER).my(space::S1_5).bg(color::border);
        let words = view()
            .flex_1()
            .pb(move || if cards() || last() { space::S0 } else { space::S6 })
            .gap(space::S0_5)
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .items_baseline()
                    .gap_x(space::S2)
                    .child(typeset(text(author), text::LABEL).text_color(color::foreground))
                    .child(typeset(text(time), text::CAPTION).tabular_nums().text_color(color::muted_foreground)),
            )
            .child(typeset(text(body), text::BODY).text_color(color::muted_foreground));
        let row = if settled.get_untracked() { appear(view()) } else { view() };
        row.accessible(true)
            .label(move || {
                let by = [author(), time()].iter().filter(|w| !w.is_empty()).map(ToString::to_string).collect::<Vec<_>>().join(", ");
                if by.is_empty() { body.get().to_string() } else { format!("{by}: {}", body.get()) }
            })
            .flex_row()
            .gap(space::S3)
            .style_when(cards, |s| card(s).rounded(radius::LG).shadow(shadow::XS).p(space::S4))
            .child(view().items_center().child(face).child(dynamic(move || (!cards() && !last()).then(|| rail.clone()))))
            .child(words)
    };
    let fresh = button()
        .label(Prop::bind(move || SharedString::from(props.fresh.with(|f| f.replace("{n}", &props.unread.get().to_string())))))
        .variant(ButtonVariant::Secondary)
        .size(Size::Small)
        .on_press(move || cx.emit(FeedEvent::Reveal));
    view()
        .w_full()
        .child(
            view()
                .items_center()
                .pb(space::S4)
                .bind_opacity(&drop)
                .bind_transform(TransformKind::TranslateY, &drop.interpolate(&[0.0, 1.0], &[-space::S2.0, 0.0]))
                .style_when(move || !waiting(), |s| s.hidden())
                .child(fresh),
        )
        .child(view().role(AccessibilityRole::List).label(props.label).gap(move || if cards() { space::S3 } else { space::S0 }).child(each(props.posts, SharedString::clone, post)))
        .child(dynamic(move || {
            (!props.more.with(|m| m.is_empty()))
                .then(|| view().items_center().pt(space::S6).child(button().label(props.more).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(FeedEvent::More))))
        }))
}
