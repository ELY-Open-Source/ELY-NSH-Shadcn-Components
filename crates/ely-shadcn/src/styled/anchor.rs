//! 0116 Anchor: a link to a section of the page, on a rule whose part beside the section in view is lit.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::{touch_height, touch_min},
    motion::{spring, state_transition},
    styled::{look::ringed, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of an [`Anchor`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AnchorVariant {
    /// The title beside the rule.
    #[default]
    Default,
    /// The section's number before the title.
    Index,
}

/// The props of [`Anchor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AnchorProps {
    /// The section's title.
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

/// A press, Return or Space reports; the lit part of the rule springs out from its middle. Stack anchors without a gap to join their rules.
#[component]
pub fn Anchor(props: AnchorProps, cx: Scope<AnchorEvent>) -> impl IntoElement {
    let current = props.current;
    let reach = animated_value(if current.get_untracked() { 1.0 } else { 0.0 });
    effect(move || spring(&reach, if current.get() { 1.0 } else { 0.0 }, motion::SNAP));
    let link = nsh_base::link()
        .current(current)
        .accessibility_label(move || Some(SharedString::from(props.jump.with(|j| j.replace("{name}", &props.label.get())))))
        .on_press(move || cx.emit(AnchorEvent::Press))
        .flex_row()
        .items_center()
        .gap(space::S2)
        .min_h(touch_height(size::CONTROL_SMALL))
        .min_w(touch_min())
        .pl(space::S3)
        .pr(space::S2)
        .border_l(stroke::BORDER)
        .border_color(color::border)
        .rounded_r(radius::SM)
        .text_color(move || if current.get() { color::foreground() } else { color::muted_foreground() })
        .hover(|s| s.text_color(color::foreground))
        .focus_visible(|s| ringed(s).border_color(color::border))
        .child(view().absolute().left(-stroke::BORDER).top(space::S0).bottom(space::S0).w(stroke::LINE).bg(color::primary).bind_opacity(&reach).bind_transform(TransformKind::ScaleY, &reach))
        .child(dynamic(move || {
            (props.variant.get() == AnchorVariant::Index).then(|| typeset(text(move || props.index.get().to_string()), text::BODY).min_w(space::S3).tabular_nums().text_color(color::muted_foreground))
        }))
        .child(typeset(text(props.label).number_of_lines(1), text::BODY));
    state_transition(link)
}
