//! 0276 PresenceAvatars: who is here now, each avatar with its status; a press on one picks that person.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size, StatusDotVariant,
    adaptive::touch_min,
    motion::state_transition,
    styled::{
        avatar::{avatar, metrics},
        avatar_group::OVERLAP,
        look::{named, ringed, says, told},
        message_bubble::joined,
        status_dot::{mark, status_dot},
        text::{fill, typeset},
        tooltip::bubble,
    },
    tokens::{color, motion, opacity, radius, space, stroke, text},
};

/// The look of a [`PresenceAvatars`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PresenceAvatarsVariant {
    /// Avatars that overlap; a name shows under a pointer.
    #[default]
    Default,
    /// One under the other, each with its name and status.
    List,
}

/// The props of [`PresenceAvatars`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PresenceAvatarsProps {
    /// What screen readers call the group.
    pub label: Prop<SharedString>,
    /// The people's names.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each person's status: 0 online, 1 away, 2 busy, 3 or more offline.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// The words: the four statuses, how many more there are (`{n}`), and what screen readers say for the button that shows them (`{n}`), which is left out without it.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// How many show before the number of the others.
    #[prop(default = 4)]
    pub max: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PresenceAvatarsVariant>,
    /// The side of an avatar: 32, 24 or 40 pt.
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

/// The dot of status `at`.
pub(crate) fn status(at: u32) -> StatusDotVariant {
    match at {
        0 => StatusDotVariant::Online,
        1 => StatusDotVariant::Idle,
        2 => StatusDotVariant::Busy,
        _ => StatusDotVariant::Offline,
    }
}

/// How many come out one after another; the ones after them come with the last.
const STAGGER: usize = 8;

/// The others come out one after another when their number is pressed.
#[component]
pub fn PresenceAvatars(props: PresenceAvatarsProps, cx: Scope<PresenceAvatarsEvent>) -> impl IntoElement {
    let list = move || props.variant.get() == PresenceAvatarsVariant::List;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let opened = signal(false);
    let side = move || metrics(props.size.get()).0;
    // On touch screens what is left of each one to press stays 44 pt.
    let overlap = move || (side() * OVERLAP).min(side().max(touch_min()) - touch_min());
    let told = told(props.names);
    let total = move || told.with(Vec::len);
    let shown = move || if opened.get() { total() } else { total().min(props.max.get() as usize) };
    let rest = move || total() - shown();
    let name = move |i: usize| props.names.with(|n| n.get(i).cloned().unwrap_or_default());
    let state = move |i: usize| props.statuses.with(|s| s.get(i).copied().unwrap_or(0).min(3));
    let face = move |(place, i): (usize, usize)| {
        let first = props.max.get_untracked() as usize;
        let enter = animated_value(if place < first || reduce_motion() { 1.0 } else { 0.0 });
        if place >= first && !reduce_motion() {
            enter.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).delay(motion::FAST / 2.0 * (place - first).min(STAGGER) as f32).easing(motion::OUT));
        }
        let said = move || joined(&[name(i), word(state(i) as usize)], ", ");
        let badge = move || view().absolute().right(-space::S0_5).bottom(-space::S0_5).p(space::S0_5).rounded(radius::FULL).bg(color::background).child(dynamic(move || mark(status(state(i)), side() / 4.0)));
        let button = nsh_base::button()
            .accessibility_label(move || Some(said()))
            .on_press(move || cx.emit(PresenceAvatarsEvent::Select(i as u32)))
            .flex_row()
            .items_center()
            .gap(space::S3)
            .ml(move || if list() { space::S0 } else { -overlap() })
            .min_w(touch_min())
            .min_h(touch_min())
            // The first one lies on top, so that no status is covered.
            .z_index(move || if list() { 0 } else { total().saturating_sub(place) as i32 })
            .style_when(list, |s| s.w_full().px(space::S2).py(space::S1_5).rounded(radius::MD))
            .hover(move |s| s.bg(move || if list() { color::accent() } else { AdaptiveColor::TRANSPARENT }))
            .style_when(move || !list(), |s| s.justify_center().rounded(radius::FULL))
            .focus_visible(ringed)
            .bind_opacity(&enter)
            .bind_transform(TransformKind::TranslateX, &enter.interpolate(&[0.0, 1.0], &[-space::S3.0, 0.0]))
            .child(
                view()
                    .relative()
                    .rounded(radius::FULL)
                    .style_when(move || !list(), |s| s.ring(stroke::LINE).ring_color(color::background))
                    .child(view().style_when(move || state(i) == 3, |s| s.opacity(opacity::DISABLED)).child(avatar().name(move || name(i)).size(props.size)))
                    .child(when(move || !list(), badge)),
            )
            .child(when(list, move || {
                view()
                    .flex_1()
                    .min_w(space::S0)
                    .child(typeset(text(move || name(i)).number_of_lines(1), text::LABEL).text_color(color::foreground))
                    .child(status_dot().label(move || word(state(i) as usize)).variant(move || status(state(i))).size(Size::Small))
            }));
        state_transition(if list() { button } else { button.tooltip(bubble(Prop::bind(move || name(i)), || false)) })
    };
    let others = move || {
        named(
            move || word(5),
            move || {
                state_transition(nsh_base::button())
                    .accessibility_label(move || Some(fill(&word(5), &[("n", &rest().to_string())])))
                    .on_press(move || opened.set(true))
                    .h(move || side().max(touch_min()))
                    .min_w(move || side().max(touch_min()))
                    .max_w(relative(1.0))
                    .style_when(list, |s| s.self_start())
                    .ml(move || if list() { space::S2 - (side().max(touch_min()) - side()) / 2.0 } else { -overlap() })
                    .items_center()
                    .justify_center()
                    .rounded(radius::FULL)
                    .text_color(color::muted_foreground)
                    .hover(|s| s.text_color(color::foreground))
                    .focus_visible(ringed)
                    .child(view().h(side).min_w(side).max_w(relative(1.0)).px(space::S0_5).items_center().justify_center().rounded(radius::FULL).ring(stroke::LINE).ring_color(color::background).bg(color::muted).child(dynamic(move || typeset(text(move || if says(&word(4)) { fill(&word(4), &[("n", &rest().to_string())]) } else { rest().to_string().into() }).number_of_lines(1), metrics(props.size.get()).1).tabular_nums())))
            },
        )
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .self_start()
        .max_w(relative(1.0))
        .style_when(list, |s| s.w_full())
        .child(dynamic(move || {
            let column = list();
            view()
                .style_when(move || !column, |s| s.flex_row().flex_wrap().items_center().pl(overlap))
                .children(told.with(|t| t[..shown()].to_vec()).into_iter().enumerate().map(face).collect::<Vec<_>>())
                .child(when(move || rest() > 0, others))
        }))
}
