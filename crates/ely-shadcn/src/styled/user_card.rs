//! 0282 UserCard: one person at a glance: avatar, role, status, where they are, a short bio, three figures and the message and call keys (reference image 2 DATA RECORD card, image 6 agent profile).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, Size, StatusDotVariant, button,
    styled::{
        avatar::{AvatarVariant, avatar},
        dialog::hatched,
        status_dot::status_dot,
        text::{measure, typeset},
    },
    tokens::{color, motion, space, stroke, text},
};

/// The look of a [`UserCard`]; `card` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum UserCardVariant {
    /// A full card: a hatched band, the avatar over its edge, the bio, the figures and the keys.
    #[default]
    Card,
    /// A narrow hover card: avatar beside the name, the status line and the keys.
    Hover,
}

/// The props of [`UserCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct UserCardProps {
    /// The person's name, shown upper case.
    pub name: Prop<SharedString>,
    /// A line about them.
    #[prop(default)]
    pub bio: Prop<SharedString>,
    /// The photo; empty shows initials.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The figure names.
    #[prop(default)]
    pub stats: Prop<Vec<SharedString>>,
    /// The figures, one per name.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The words: role, status, location, the message key, the call key.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The status lamp: 0 online, 1 away, 2 busy, 3 offline.
    #[prop(default)]
    pub presence: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<UserCardVariant>,
}

/// What a [`UserCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UserCardEvent {
    /// The message key was pressed.
    Message,
    /// The call key was pressed.
    Call,
}

/// A user card: the hatched band slides across as the card appears, the avatar drops onto its edge, and the figures rise in one after another.
#[component]
pub fn UserCard(props: UserCardProps, cx: Scope<UserCardEvent>) -> impl IntoElement {
    let hover = move || props.variant.get() == UserCardVariant::Hover;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let arrive = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
    if !reduce_motion() {
        arrive.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::SLOW).easing(motion::OUT));
    }
    let lamp = move || match props.presence.get() {
        1 => StatusDotVariant::Idle,
        2 => StatusDotVariant::Busy,
        3 => StatusDotVariant::Offline,
        _ => StatusDotVariant::Online,
    };
    let face = move |size: Size| view().p(stroke::BORDER).bg(color::card).child(avatar().name(props.name).src(props.src).variant(AvatarVariant::Square).size(size));
    let who = move || {
        view()
            .gap(space::S1)
            .child(typeset(text(props.name), text::TITLE).uppercase().number_of_lines(1).text_color(color::foreground))
            .child(typeset(text(move || word(0)), text::LABEL).uppercase().text_color(color::accent))
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(space::S3)
                    .child(status_dot().label(Prop::bind(move || word(1))).variant(Prop::bind(lamp)).size(Size::Small))
                    .child(typeset(text(move || word(2)), text::MICRO).uppercase().text_color(color::muted_foreground)),
            )
    };
    let keys = move || {
        view()
            .flex_row()
            .gap(space::S2)
            .child(view().flex_1().child(button().label(Prop::bind(move || word(3))).variant(ButtonVariant::Primary).on_press(move || cx.emit(UserCardEvent::Message))))
            .child(view().flex_1().child(button().label(Prop::bind(move || word(4))).variant(ButtonVariant::Outline).on_press(move || cx.emit(UserCardEvent::Call))))
    };
    let room = signal(f32::INFINITY);
    let fit = computed(move || {
        let need = props.values.with(|v| v.iter().map(|w| measure(w, text::READOUT)).fold(0.0, f32::max));
        if room.get() + 0.5 >= need { 1.0 } else { room.get() / need }
    });
    let figures = move || {
        view().flex_row().border_t(stroke::HAIRLINE).border_b(stroke::HAIRLINE).border_color(color::border).children((0..props.stats.with(Vec::len)).map(|i| {
            let rise = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
            if !reduce_motion() {
                rise.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).delay(motion::FAST * (i + 2) as f32).easing(motion::OUT));
            }
            view()
                .flex_1()
                .py(space::S2)
                .items_center()
                .border_l(if i == 0 { space::S0 } else { stroke::HAIRLINE })
                .border_color(color::border)
                .accessible(true)
                .label(move || format!("{}: {}", props.stats.with(|s| s.get(i).cloned().unwrap_or_default()), props.values.with(|v| v.get(i).cloned().unwrap_or_default())))
                .bind_opacity(&rise)
                .bind_transform(TransformKind::TranslateY, &rise.interpolate(&[0.0, 1.0], &[space::S2.0, 0.0]))
                .on_layout(move |frame: &Bounds<Points>| room.set(frame.size.width.0 - space::S2.0 * 2.0))
                .child(
                    typeset(text(move || props.values.with(|v| v.get(i).cloned().unwrap_or_default())), text::READOUT)
                        .text_size(move || text::READOUT.size * fit.get())
                        .line_height(move || text::READOUT.line_height * fit.get())
                        .whitespace_nowrap()
                        .text_color(color::foreground),
                )
                .child(typeset(text(move || props.stats.with(|s| s.get(i).cloned().unwrap_or_default())), text::MICRO).uppercase().text_color(color::muted_foreground))
        }).collect::<Vec<_>>())
    };
    let card = move || {
        view()
            .child(
                view()
                    .relative()
                    .h(space::S9)
                    .overflow_hidden()
                    .border_b(stroke::BORDER)
                    .border_color(color::foreground)
                    .child(view().absolute().inset(space::S0).bind_transform(TransformKind::TranslateX, &arrive.interpolate(&[0.0, 1.0], &[-space::S9.0, 0.0])).child(hatched())),
            )
            .child(
                view()
                    .gap(space::S3)
                    .px(space::S4)
                    .pb(space::S4)
                    .child(view().mt(-space::S7).self_start().bind_transform(TransformKind::TranslateY, &arrive.interpolate(&[0.0, 1.0], &[-space::S3.0, 0.0])).child(face(Size::Large)))
                    .child(who())
                    .child(typeset(text(props.bio), text::BODY).text_color(color::card_foreground))
                    .child(figures())
                    .child(keys()),
            )
    };
    let compact = move || {
        view()
            .gap(space::S3)
            .p(space::S3)
            .child(view().flex_row().items_center().gap(space::S3).child(face(Size::Default)).child(view().flex_1().min_w(space::S0).child(who())))
            .child(keys())
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.name)
        .w_full()
        .max_w(move || if hover() { space::S9 * 6.0 } else { space::S9 * 8.0 })
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .overflow_hidden()
        .bind_opacity(&arrive)
        .child(dynamic(move || if hover() { compact().into_element() } else { card().into_element() }))
}
