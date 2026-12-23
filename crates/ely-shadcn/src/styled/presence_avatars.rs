//! 0276 PresenceAvatars: who is here now, each avatar with a status square; a press on one picks that person (reference image 6 agent roster, image 4 status lamps).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size, StatusDotVariant,
    adaptive::touch_slop,
    motion::{animate, state_transition},
    styled::{
        avatar::{AvatarVariant, avatar, metrics},
        status_dot::status_dot,
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`PresenceAvatars`]; `stack` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PresenceAvatarsVariant {
    /// Overlapping avatars; the one under the pointer lifts and shows its name tag.
    #[default]
    Stack,
    /// A column: avatar, name and status word on each line.
    Roster,
}

/// The props of [`PresenceAvatars`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PresenceAvatarsProps {
    /// What screen readers call the group.
    pub label: Prop<SharedString>,
    /// The people's names.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each person's status: 0 online, 1 away, 2 busy, 3 offline.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// The words: the four statuses, the count (`{n}`), its spoken form (`{n}`).
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// How many show before the count; the count opens the rest.
    #[prop(default = 4)]
    pub max: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PresenceAvatarsVariant>,
    /// The avatar side: 32, 24 or 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`PresenceAvatars`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PresenceAvatarsEvent {
    /// A person was picked: their index in `names`.
    #[args(index)]
    Select(u32),
}

/// The status dot look for status `at`.
fn lamp(at: u32) -> StatusDotVariant {
    match at {
        1 => StatusDotVariant::Idle,
        2 => StatusDotVariant::Busy,
        3 => StatusDotVariant::Offline,
        _ => StatusDotVariant::Online,
    }
}

/// The corner square fill for status `at`.
fn corner(at: u32) -> AdaptiveColor {
    match at {
        1 => color::muted_foreground(),
        2 => color::accent(),
        3 => color::border(),
        _ => color::signal(),
    }
}

/// Presence avatars: the hovered face rises half a step with its name tag dropping in under it, and the count key slides the hidden faces out one after another.
#[component]
pub fn PresenceAvatars(props: PresenceAvatarsProps, cx: Scope<PresenceAvatarsEvent>) -> impl IntoElement {
    let roster = move || props.variant.get() == PresenceAvatarsVariant::Roster;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let (opened, near) = (signal(false), signal(None::<usize>));
    let side = move || metrics(props.size.get()).0;
    let total = move || props.names.with(Vec::len);
    let shown = move || if opened.get() { total() } else { total().min(props.max.get() as usize) };
    let rest = move || total() - shown();
    let name = move |i: usize| props.names.with(|n| n.get(i).cloned().unwrap_or_default());
    let status = move |i: usize| props.statuses.with(|s| s.get(i).copied().unwrap_or(0));
    let face = move |i: usize| {
        let (lift, enter) = (animated_value(0.0), animated_value(if i < props.max.get_untracked() as usize { 1.0 } else { 0.0 }));
        effect(move || animate(&lift, if near.get() == Some(i) && !roster() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
        if reduce_motion() {
            enter.set(1.0);
        } else if i >= props.max.get_untracked() as usize {
            enter.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).delay(motion::FAST / 2.0 * (i - props.max.get_untracked() as usize) as f32).easing(motion::OUT));
        }
        let said = move || format!("{}, {}", name(i), word(status(i) as usize));
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(SharedString::from(said())))
            .on_press(move || cx.emit(PresenceAvatarsEvent::Select(i as u32)))
            .on_mouse_enter(move |_: &MouseEvent| near.set(Some(i)))
            .on_mouse_leave(move |_: &MouseEvent| near.set(None))
            .hit_slop(move || touch_slop(nsh_core::Size::new(side(), side())))
            .relative()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .ml(move || if roster() || i == 0 { space::S0 } else { -(side() / 3.0) })
            .rounded(radius::KEY)
            .border(stroke::FOCUS)
            .border_color(AdaptiveColor::TRANSPARENT)
            .focus_visible(|s| s.border_color(color::ring))
            .bind_opacity(&enter)
            .bind_transform(TransformKind::TranslateX, &enter.interpolate(&[0.0, 1.0], &[-space::S3.0, 0.0]))
            .bind_transform(TransformKind::TranslateY, &lift.interpolate(&[0.0, 1.0], &[0.0, -space::S1.0]))
            .child(
                view()
                    .relative()
                    .p(stroke::HAIRLINE)
                    .bg(color::background)
                    .rounded(radius::KEY)
                    .style_when(move || status(i) == 3, |s| s.opacity(0.5))
                    .child(avatar().name(move || name(i)).variant(AvatarVariant::Square).size(props.size))
                    .child(when(move || !roster(), move || view().absolute().right(-stroke::BORDER).bottom(-stroke::BORDER).size(space::S2).border(stroke::HAIRLINE).border_color(color::background).bg(move || corner(status(i))))),
            )
            .child(when(roster, move || {
                view()
                    .flex_1()
                    .child(typeset(text(move || name(i)), text::LABEL).uppercase().number_of_lines(1).text_color(color::foreground))
                    .child(status_dot().label(move || word(status(i) as usize)).variant(move || lamp(status(i))).size(Size::Small))
            }))
            .child(when(move || near.get() == Some(i) && !roster(), move || {
                typeset(text(move || name(i)), text::MICRO)
                    .uppercase()
                    .absolute()
                    .top(side() + space::S2)
                    .left(space::S0)
                    .px(space::S1)
                    .bg(color::inverse)
                    .text_color(color::inverse_foreground)
                    .number_of_lines(1)
                    .bind_opacity(&lift)
            }))
    };
    let count = move || {
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(SharedString::from(word(5).replace("{n}", &rest().to_string()))))
            .on_press(move || opened.set(true))
            .size(side)
            .ml(move || if roster() { space::S0 } else { -(side() / 3.0) })
            .items_center()
            .justify_center()
            .rounded(radius::KEY)
            .border(stroke::BORDER)
            .border_color(color::foreground)
            .bg(color::foreground)
            .hover(|s| s.bg(color::accent).border_color(color::accent))
            .focus_visible(|s| s.border_color(color::ring))
            .child(typeset(text(move || SharedString::from(word(4).replace("{n}", &rest().to_string()))), metrics(props.size.get()).1).text_color(color::background))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .self_start()
        .child(dynamic(move || {
            let faces = (0..shown()).map(face).collect::<Vec<_>>();
            let column = roster();
            view()
                .gap(if column { space::S2 } else { space::S0 })
                .style_when(move || !column, |s| s.flex_row().items_center())
                .children(faces)
                .child(when(move || rest() > 0, count))
        }))
}
