//! 0066 Link: underlined words that lead somewhere, in a sentence or, with an arrow, out of the app.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_slop,
    motion::control_transition,
    styled::{
        icon::{IconGlyph, icon, side},
        look::{dimmed, ringed, says},
        text::{measure, typeset},
    },
    tokens::{color, radius, space, text},
};

/// The look of a [`Link`]; `inline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LinkVariant {
    /// The words alone, for a link in a sentence.
    #[default]
    Inline,
    /// An arrow after the words, for a link out of the app.
    External,
}

/// The props of [`Link`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LinkProps {
    /// The words; screen readers hear a link.
    pub text: Prop<SharedString>,
    /// The address a press opens outside the app; empty only reports the press.
    #[prop(default)]
    pub href: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LinkVariant>,
    /// No presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Link`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LinkEvent {
    /// It was pressed.
    Press,
}

/// A press, Return or Space opens `href`; touches reach it 44 pt around without the line it sits in growing.
#[component]
pub fn Link(props: LinkProps, cx: Scope<LinkEvent>) -> impl IntoElement {
    let external = move || props.variant.get() == LinkVariant::External;
    let width = move || {
        let arrow = if external() { space::S0_5 + side(Size::Small) } else { space::S0 };
        px(props.text.with(|words| measure(words, text::LABEL))) + arrow
    };
    nsh_base::link()
        .href(move || props.href.with(|h| (!h.is_empty()).then(|| h.clone())))
        .accessibility_label(move || Some(props.text.get()))
        .disabled(props.disabled)
        .on_press(move || cx.emit(LinkEvent::Press))
        // One that takes no press leaves the touches around it to its neighbors.
        .hit_slop(move || match props.disabled.get() {
            true => EdgeInsets::default(),
            false => touch_slop(nsh_core::Size::new(width(), text::LABEL.line_height)),
        })
        .group()
        .flex_row()
        .items_center()
        .gap(space::S0_5)
        .flex_shrink(1.0)
        .min_h(auto())
        .rounded(radius::SM)
        .text_color(color::foreground)
        .focus_visible(ringed)
        .disabled_style(dimmed)
        .style_when(move || !props.text.with(|t| says(t)), |s| s.hidden())
        .child(
            typeset(text(props.text), text::LABEL)
                .flex_shrink(1.0)
                .underline()
                .underline_offset(space::S1)
                .text_decoration_color(color::border)
                .group_hover(|s| s.text_decoration_color(color::foreground))
                .group_active(|s| s.text_decoration_color(color::foreground)),
        )
        .child(dynamic(move || {
            external().then(|| control_transition(view()).group_hover(|s| s.translate_x(space::S0_5).translate_y(-space::S0_5)).child(icon().glyph(IconGlyph::ArrowUpRight).size(Size::Small)))
        }))
}
