//! 0192 Banner: one message across the top of a page about the whole app, with its action and a close key (reference image 7 hazard ladder, image 6 header strip).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::state_transition,
    styled::{icon::{IconGlyph, icon}, text::typeset},
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of a [`Banner`]; `info` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BannerVariant {
    /// An ink strip with bone type.
    #[default]
    Info,
    /// A vermilion strip with a hazard ladder marching along its foot.
    Warning,
}

/// The props of [`Banner`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BannerProps {
    /// The message.
    pub message: Prop<SharedString>,
    /// The action key; empty shows none.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// What screen readers hear on the close key; empty shows none.
    #[prop(default)]
    pub dismiss: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BannerVariant>,
}

/// What a [`Banner`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BannerEvent {
    /// The action key was pressed.
    Action,
    /// The close key was pressed.
    Dismiss,
}

/// A banner: it drops in from the top edge; the warning ladder marches while it shows.
#[component]
pub fn Banner(props: BannerProps, cx: Scope<BannerEvent>) -> impl IntoElement {
    let warn = move || props.variant.get() == BannerVariant::Warning;
    let ink = move || if warn() { color::accent_foreground() } else { color::background() };
    let drop = animated_value(0.0);
    let march = animated_value(0.0);
    if !reduce_motion() {
        drop.keyframes([Keyframe::new(-space::S6.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
        march.keyframes([Keyframe::new(0.0), Keyframe::new(-space::S6.0)], KeyframeTiming::new(motion::PULSE).infinite());
    }
    let action = state_transition(nsh_base::button())
        .accessibility_label(move || Some(props.action.get()))
        .on_press(move || cx.emit(BannerEvent::Action))
        .flex_row()
        .items_center()
        .gap(space::S1)
        .min_h(touch_height(size::CONTROL))
        .px(space::S2)
        .border_b(stroke::BORDER)
        .border_color(ink)
        .hover(|s| s.opacity(0.8))
        .focus_visible(|s| s.opacity(0.8))
        .style_when(move || props.action.with(|a| a.is_empty()), |s| s.hidden())
        .child(typeset(text(props.action), text::LABEL).uppercase().text_color(ink))
        .child(view().text_color(ink).child(icon().glyph(IconGlyph::ArrowRight).size(Size::Small)));
    let close = state_transition(nsh_base::button())
        .accessibility_label(move || Some(props.dismiss.get()))
        .hit_slop(move || touch_slop(nsh_core::Size::new(size::CONTROL, size::CONTROL)))
        .on_press(move || cx.emit(BannerEvent::Dismiss))
        .size(size::CONTROL)
        .items_center()
        .justify_center()
        .text_color(ink)
        .hover(|s| s.opacity(0.8))
        .focus_visible(|s| s.border(stroke::FOCUS).border_color(ink))
        .style_when(move || props.dismiss.with(|d| d.is_empty()), |s| s.hidden())
        .child(icon().glyph(IconGlyph::Close).size(Size::Small));
    view()
        .accessible(true)
        .role(AccessibilityRole::Alert)
        .label(props.message)
        .w_full()
        .overflow_hidden()
        .bg(move || if warn() { color::accent() } else { color::foreground() })
        .bind_transform(TransformKind::TranslateY, &drop)
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(space::S3)
                .px(space::S4)
                .py(space::S2)
                .child(view().text_color(ink).child(icon().glyph(move || if warn() { IconGlyph::Alert } else { IconGlyph::Power }).size(Size::Small)))
                .child(typeset(text(props.message), text::BODY).flex_1().min_w(space::S9 * 3.0).text_color(ink))
                .child(action)
                .child(close),
        )
        .child(
            view()
                .h(space::S1)
                .overflow_hidden()
                .bg(color::accent)
                .style_when(move || !warn(), |s| s.hidden())
                .child(view().flex_row().gap(space::S3).w(space::S9 * 40.0).bind_transform(TransformKind::TranslateX, &march).children((0..80).map(|_| view().w(space::S3).h(space::S1).bg(color::foreground)))),
        )
}
