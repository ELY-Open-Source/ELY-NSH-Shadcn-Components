//! 0117 BackButton: the way to the previous screen, a framed key with a left arrow or the bare arrow with the previous screen's name; hover pulls the arrow left and a press shoots it out (reference image 2 return keys, image 4 navigation bar).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    motion::{animate, state_transition},
    styled::{
        button::height,
        icon::{IconGlyph, icon},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`BackButton`]; `key` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BackButtonVariant {
    /// A framed key: the arrow and the label.
    #[default]
    Key,
    /// No frame: the arrow and the previous screen's name, as a navigation bar's.
    Bare,
}

/// The props of [`BackButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BackButtonProps {
    /// The key's words, upper case.
    pub label: Prop<SharedString>,
    /// What screen readers say.
    pub announce: Prop<SharedString>,
    /// The previous screen's name, shown by the bare look.
    #[prop(default)]
    pub parent: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BackButtonVariant>,
    /// The height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`BackButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BackButtonEvent {
    /// It was pressed; the app goes back.
    Press,
}

/// A press, Return or Space reports; the arrow pulls left over `FAST` on hover and shoots out over `BASE` on press.
#[component]
pub fn BackButton(props: BackButtonProps, cx: Scope<BackButtonEvent>) -> impl IntoElement {
    let bare = move || props.variant.get() == BackButtonVariant::Bare;
    let pull = animated_value(0.0);
    let hot = signal(false);
    effect(move || animate(&pull, if hot.get() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
    let side = move || height(props.size.get());
    state_transition(nsh_base::button())
        .accessibility_label(move || Some(props.announce.get()))
        .on_press(move || {
            animate(&pull, 2.0, motion::BASE, motion::IN);
            cx.emit(BackButtonEvent::Press);
        })
        .on_mouse_enter(move |_: &MouseEvent| hot.set(true))
        .on_mouse_leave(move |_: &MouseEvent| {
            hot.set(false);
        })
        .hit_slop(move || touch_slop(nsh_core::Size::new(side(), side())))
        .flex_row()
        .items_center()
        .gap(space::S2)
        .h(side)
        .px(move || if bare() { space::S0 } else { space::S3 })
        .rounded(radius::KEY)
        .border(move || if bare() { space::S0 } else { stroke::BORDER })
        .border_color(color::foreground)
        .bg(move || if bare() { AdaptiveColor::TRANSPARENT } else { color::card() })
        .text_color(color::foreground)
        .hover(|s| s.text_color(color::accent))
        .active(|s| s.bg(color::muted))
        .focus_visible(|s| s.border_color(color::ring).text_color(color::ring))
        .child(
            view().overflow_hidden().child(
                icon()
                    .glyph(IconGlyph::ArrowRight)
                    .size(Size::Small)
                    .scale_x(-1.0)
                    .bind_transform(TransformKind::TranslateX, &pull.interpolate(&[0.0, 1.0, 2.0], &[0.0, -space::S1.0, -space::S5.0])),
            ),
        )
        .child(typeset(text(move || if bare() { props.parent.get() } else { props.label.get() }).number_of_lines(1), text::LABEL))
}
