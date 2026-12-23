//! 0116 Anchor: a jump to a section of the page on a vertical ruler; the section in view extends its tick into a vermilion pointer, the index look numbers each stop (reference image 6 datasheet index, image 1 ruler ticks).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of an [`Anchor`]; `ruler` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AnchorVariant {
    /// A tick on the ruler before the title.
    #[default]
    Ruler,
    /// The section's two-digit number between the tick and the title.
    Index,
}

/// The props of [`Anchor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AnchorProps {
    /// The section's title, upper case.
    pub label: Prop<SharedString>,
    /// What screen readers say for the jump, `{name}` the title.
    pub jump: Prop<SharedString>,
    /// The section's number from 1, shown by the index look.
    #[prop(default)]
    pub index: Prop<u32>,
    /// The section in view; screen readers say it is current.
    #[prop(default)]
    pub current: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AnchorVariant>,
}

/// What an [`Anchor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AnchorEvent {
    /// It was pressed; the app scrolls to the section.
    Press,
}

/// A press, Return or Space reports; the tick extends over `BASE` while current, part way on hover.
#[component]
pub fn Anchor(props: AnchorProps, cx: Scope<AnchorEvent>) -> impl IntoElement {
    let current = props.current;
    let hot = signal(false);
    let reach = animated_value(if current.get_untracked() { 1.0 } else { 0.0 });
    effect(move || animate(&reach, if current.get() { 1.0 } else if hot.get() { 0.5 } else { 0.0 }, motion::BASE, motion::OUT));
    state_transition(nsh_base::link())
        .current(current)
        .accessibility_label(move || Some(SharedString::from(props.jump.with(|j| j.replace("{name}", &props.label.get())))))
        .on_press(move || cx.emit(AnchorEvent::Press))
        .on_mouse_enter(move |_: &MouseEvent| hot.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hot.set(false))
        .flex_row()
        .items_center()
        .gap(space::S2)
        .min_h(move || touch_height(size::CONTROL_SMALL))
        .border_l(stroke::BORDER)
        .border_color(color::border)
        .text_color(move || if current.get() { color::foreground() } else { color::muted_foreground() })
        .hover(|s| s.text_color(color::foreground))
        .focus_visible(|s| s.text_color(color::ring))
        .child(
            view()
                .w(space::S4)
                .h(stroke::BORDER)
                .bg(move || if current.get() { color::primary() } else { color::border() })
                .origin_left()
                .bind_transform(TransformKind::ScaleX, &reach.interpolate(&[0.0, 1.0], &[0.5, 1.0])),
        )
        .child(dynamic(move || {
            (props.variant.get() == AnchorVariant::Index).then(|| typeset(text(move || format!("{:02}", props.index.get())), text::CAPTION).text_color(color::muted_foreground))
        }))
        .child(typeset(text(props.label).number_of_lines(1), text::LABEL))
}
