//! 0089 AvatarGroup: overlapping avatars and a count of the rest; hover, focus or a press fans the stack out along its rail (reference image 6 agent roster, image 3 chip rows).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_min, touch_slop},
    motion::{animate, state_transition},
    styled::{
        avatar::{AvatarVariant, avatar, metrics},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke},
};

/// The look of an [`AvatarGroup`]; `stack` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AvatarGroupVariant {
    /// Avatars overlap by half; hover, focus or a press fans them out.
    #[default]
    Stack,
    /// Avatars side by side on a hairline rail.
    Row,
}

/// The props of [`AvatarGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarGroupProps {
    /// The people's names.
    pub names: Prop<Vec<SharedString>>,
    /// What screen readers call the group.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// How many avatars show before the count.
    #[prop(default = 4)]
    pub max: Prop<u32>,
    /// The count's text: `{n}` is how many more.
    #[prop(default)]
    pub overflow: Prop<SharedString>,
    /// What screen readers hear for the count: `{n}` is how many more.
    #[prop(default)]
    pub more: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AvatarGroupVariant>,
    /// The avatar side: 32, 24 or 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What an [`AvatarGroup`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AvatarGroupEvent {
    /// The group was pressed.
    Press,
}

/// A group; the stack fans out or closes over `BASE`, each avatar `FAST / 4` after the one before.
#[component]
pub fn AvatarGroup(props: AvatarGroupProps, cx: Scope<AvatarGroupEvent>) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let (hovered, pinned) = (signal(false), signal(false));
    let fan = animated_value(0.0);
    effect(move || {
        let open = variant.get() == AvatarGroupVariant::Row || hovered.get() || pinned.get();
        animate(&fan, if open { 1.0 } else { 0.0 }, motion::BASE, motion::OUT);
    });
    let shown = move || props.names.with(|n| n.len().min(props.max.get() as usize));
    let rest = move || props.names.with(|n| n.len()) - shown();
    let side = move || metrics(size.get()).0;
    let announce = move || {
        let names = props.names.with(|n| n[..shown()].join(", "));
        let more = if rest() > 0 { format!(", {}", props.more.with(|m| m.replace("{n}", &rest().to_string()))) } else { String::new() };
        SharedString::from(format!("{}: {names}{more}", props.label.get()))
    };
    let row = dynamic(move || {
        let (n, pitch) = (shown() + usize::from(rest() > 0), side() + space::S1);
        view()
            .relative()
            .flex_row()
            .h(side)
            .w(pitch * n as f32 - space::S1)
            .child(view().absolute().left(space::S0).right(space::S0).top(side() / 2.0).h(stroke::HAIRLINE).bg(color::border).bind_opacity(&fan))
            .children(
                (0..n)
                    .map(|i| {
                        let shift = fan.interpolate(&[0.0, 1.0], &[-(i as f32) * pitch.0 / 2.0, 0.0]);
                        let face = if i < shown() {
                            avatar().name(props.names.with(|names| names[i].clone())).variant(AvatarVariant::Square).size(size.get()).into_element()
                        } else {
                            typeset(text(move || SharedString::from(props.overflow.with(|o| o.replace("{n}", &rest().to_string())))), metrics(size.get()).1)
                                .size(side())
                                .text_center()
                                .pt((side() - metrics(size.get()).1.line_height) / 2.0)
                                .rounded(radius::KEY)
                                .bg(color::foreground)
                                .text_color(color::background)
                                .into_element()
                        };
                        view().absolute().left(pitch * i as f32).p(stroke::HAIRLINE).m(-stroke::HAIRLINE).bg(color::background).rounded(radius::KEY).bind_transform(TransformKind::TranslateX, &shift).child(face)
                    })
                    .collect::<Vec<_>>(),
            )
    });
    state_transition(nsh_base::button())
        .accessibility_label(move || Some(announce()))
        .on_press(move || {
            pinned.update(|p| *p = !*p);
            cx.emit(AvatarGroupEvent::Press);
        })
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .hit_slop(move || touch_slop(nsh_core::Size::new(side(), side())))
        .min_w(touch_min())
        .self_start()
        .rounded(radius::KEY)
        .focus_visible(|s| s.border_color(color::ring))
        .border(stroke::FOCUS)
        .border_color(AdaptiveColor::TRANSPARENT)
        .child(row)
}
