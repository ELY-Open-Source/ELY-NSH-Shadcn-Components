//! 0282 UserCard: one person at a glance: avatar, role, status and place, a short bio, three figures, and buttons to write and to call.

use nsh_core::prelude::*;

use crate::{
    ButtonVariant, IconGlyph, Size, button,
    styled::{
        avatar::avatar,
        look::{card, named, says, told},
        message_bubble::{aside, joined},
        presence_avatars::status,
        status_dot::status_dot,
        text::{measure, typeset},
    },
    tokens::{color, space, text},
};

/// The look of a [`UserCard`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum UserCardVariant {
    /// Everything: who it is, the bio, the figures and the buttons.
    #[default]
    Default,
    /// Who it is and the buttons, for a card that shows under a pointer.
    Compact,
}

/// The props of [`UserCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct UserCardProps {
    /// The person's name.
    pub name: Prop<SharedString>,
    /// A line or two about them; empty shows none.
    #[prop(default)]
    pub bio: Prop<SharedString>,
    /// The photo; empty shows initials.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// What each figure counts.
    #[prop(default)]
    pub stats: Prop<Vec<SharedString>>,
    /// The figures, one for each of `stats`.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The words: role, status, place, and the buttons to write and to call. What has no word is left out.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The dot of the status: 0 online, 1 away, 2 busy, 3 or more offline.
    #[prop(default)]
    pub presence: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<UserCardVariant>,
}

/// What a [`UserCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UserCardEvent {
    /// The button to write was pressed.
    Message,
    /// The button to call was pressed.
    Call,
}

/// A figure that has no room for its size shrinks with the others.
#[component]
pub fn UserCard(props: UserCardProps, cx: Scope<UserCardEvent>) -> impl IntoElement {
    let compact = move || props.variant.get() == UserCardVariant::Compact;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let who = move || {
        let role = move || typeset(text(move || word(0)).number_of_lines(1), text::BODY).text_color(color::muted_foreground);
        let place = move || {
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_x(space::S3)
                .pt(space::S1)
                .child(when(move || says(&word(1)), move || status_dot().label(Prop::bind(move || word(1))).variant(Prop::bind(move || status(props.presence.get()))).size(Size::Small)))
                .child(when(move || says(&word(2)), move || aside(text(move || word(2)).number_of_lines(1)).flex_shrink(1.0)))
        };
        view().flex_row().items_start().gap(space::S4).child(avatar().name(props.name).src(props.src).size(Size::Large)).child(
            view()
                .flex_1()
                .min_w(space::S0)
                .child(typeset(text(props.name).number_of_lines(1), text::TITLE).role(AccessibilityRole::Header).text_color(color::card_foreground))
                .child(when(move || says(&word(0)), role))
                .child(when(move || says(&word(1)) || says(&word(2)), place)),
        )
    };
    let buttons = move || {
        view()
            .flex_row()
            .gap(space::S2)
            .child(named(move || word(3), move || view().flex_1().child(button().icon(Some(IconGlyph::Chat)).label(move || word(3)).on_press(move || cx.emit(UserCardEvent::Message)))))
            .child(named(move || word(4), move || view().flex_1().child(button().icon(Some(IconGlyph::Camera)).label(move || word(4)).variant(ButtonVariant::Outline).on_press(move || cx.emit(UserCardEvent::Call)))))
    };
    let (stats, room) = (told(props.stats), signal(f32::INFINITY));
    let fit = computed(move || {
        let need = props.values.with(|v| stats.with(|s| s.iter().filter_map(|i| v.get(*i)).map(|w| measure(w, text::H2)).fold(0.0, f32::max)));
        if need <= 0.0 || room.get() + 0.5 >= need { 1.0 } else { (room.get() / need).max(0.0) }
    });
    let figure = move |i: usize| {
        let name = move || props.stats.with(|s| s.get(i).cloned().unwrap_or_default());
        let value = move || props.values.with(|v| v.get(i).cloned().unwrap_or_default());
        view()
            .flex_1()
            .min_w(space::S0)
            .accessible(true)
            .label(move || joined(&[name(), value()], ": "))
            .on_layout(move |frame: &Bounds<Points>| room.set(frame.size.width.0))
            .child(named(value, move || {
                typeset(text(value), text::H2)
                    .text_size(move || text::H2.size * fit.get())
                    .line_height(move || text::H2.line_height * fit.get())
                    .whitespace_nowrap()
                    .tabular_nums()
                    .text_color(color::card_foreground)
            }))
            .child(aside(text(name).number_of_lines(1)))
    };
    card(view())
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.name)
        .w_full()
        .max_w(move || if compact() { space::S16 * 5.0 } else { space::S16 * 6.0 })
        .gap(space::S4)
        .p(move || if compact() { space::S4 } else { space::S6 })
        .child(who())
        .child(when(move || !compact() && props.bio.with(|b| says(b)), move || typeset(text(props.bio), text::BODY).text_color(color::card_foreground)))
        .child(when(move || !compact() && !stats.with(Vec::is_empty), move || view().flex_row().gap(space::S4).child(dynamic(move || stats.get().into_iter().map(figure).collect::<Vec<_>>()))))
        .child(when(move || says(&word(3)) || says(&word(4)), buttons))
}