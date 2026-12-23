//! 0066 Link: underlined ink text whose vermilion rule draws across on hover, the underline in the ring color with keyboard focus; the external look adds an arrow that lifts (reference image 6 SOURCE links, image 1 underlines).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_min,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        text::typeset,
    },
    tokens::{color, motion, space, stroke, text},
};

/// The look of a [`Link`]; `inline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LinkVariant {
    /// Body type with a hairline under it, for a link inside a sentence.
    #[default]
    Inline,
    /// Upper-case label type and an up-right arrow, for a link out of the app.
    External,
}

/// The props of [`Link`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LinkProps {
    /// The words; screen readers hear a link.
    pub text: Prop<SharedString>,
    /// Where a press goes, opened outside the app; empty only reports the press.
    #[prop(default)]
    pub href: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LinkVariant>,
    /// No pressing; drawn gray.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Link`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LinkEvent {
    /// It was pressed.
    Press,
}

/// A press, Return or Space opens `href` outside the app; hover draws the vermilion rule over `BASE`.
#[component]
pub fn Link(props: LinkProps, cx: Scope<LinkEvent>) -> impl IntoElement {
    let disabled = props.disabled;
    let external = move || props.variant.get() == LinkVariant::External;
    let hot = signal(false);
    let rule = animated_value(0.0);
    effect(move || animate(&rule, if hot.get() && !disabled.get() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let face = move || if external() { text::LABEL } else { text::BODY };
    let ink = move || if disabled.get() { color::muted_foreground() } else { color::foreground() };
    state_transition(nsh_base::link())
        .group()
        .href(move || props.href.with(|h| (!h.is_empty()).then(|| h.clone())))
        .accessibility_label(move || Some(props.text.get()))
        .disabled(disabled)
        .on_open(move |href: &SharedString| log::info!("link opens {href}"))
        .on_press(move || cx.emit(LinkEvent::Press))
        .on_mouse_enter(move |_: &MouseEvent| hot.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hot.set(false))
        .min_w(touch_min())
        .min_h(touch_min())
        .flex_row()
        .items_center()
        .gap(space::S1)
        .child(
            view()
                .relative()
                .child(dynamic(move || typeset(text(props.text), face()).text_color(ink)))
                .child(view().absolute().left(space::S0).right(space::S0).bottom(space::S0).h(stroke::BORDER).bg(ink).group_focus_visible(|s| s.bg(color::ring)))
                .child(view().absolute().left(space::S0).right(space::S0).bottom(space::S0).h(stroke::BORDER).bg(color::primary).origin_left().bind_transform(TransformKind::ScaleX, &rule)),
        )
        .child(dynamic(move || {
            external().then(|| {
                icon()
                    .glyph(IconGlyph::ArrowUpRight)
                    .size(Size::Small)
                    .bind_transform(TransformKind::TranslateX, &rule.interpolate(&[0.0, 1.0], &[0.0, stroke::BORDER.0]))
                    .bind_transform(TransformKind::TranslateY, &rule.interpolate(&[0.0, 1.0], &[0.0, -stroke::BORDER.0]))
            })
        }))
}
