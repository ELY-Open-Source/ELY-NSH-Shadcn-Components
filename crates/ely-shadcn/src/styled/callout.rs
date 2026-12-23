//! 0196 Callout: a note pinned to a point of a drawing by a square leader, its title and text in a ruled box (reference image 1 callout leaders, image 7 warning plates).

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{icon::{IconGlyph, icon}, text::typeset},
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`Callout`]; `note` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CalloutVariant {
    /// An ink leader and a card box.
    #[default]
    Note,
    /// A vermilion leader and rail with the warning glyph.
    Warning,
}

/// The props of [`Callout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CalloutProps {
    /// The note's title.
    pub title: Prop<SharedString>,
    /// The note.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CalloutVariant>,
}

/// A callout: an anchor dot, a leader down and across, and the note box at its end.
#[component]
pub fn Callout(props: CalloutProps) -> impl IntoElement {
    let warn = move || props.variant.get() == CalloutVariant::Warning;
    let line = move || if warn() { color::accent() } else { color::foreground() };
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.title)
        .flex_row()
        .items_start()
        .self_start()
        .max_w(relative(1.0))
        .child(
            canvas(move || {
                let (dot, run, line_w) = (space::S2.0, space::S5.0, stroke::HAIRLINE.0);
                let ink = nsh_core::prelude::color(line());
                Painter::new()
                    .fill_color(ink)
                    .fill_rect(0.0, 0.0, dot, dot)
                    .fill_rect((dot - line_w) / 2.0, dot, line_w, run)
                    .fill_rect((dot - line_w) / 2.0, dot + run - line_w, run + dot / 2.0, line_w)
            })
            .w(space::S5 + space::S2)
            .h(space::S5 + space::S2),
        )
        .child(
            view()
                .mt(space::S5)
                .max_w(space::S9 * 5.0)
                .flex_shrink(1.0)
                .flex_row()
                .rounded(radius::MICRO)
                .border(stroke::BORDER)
                .border_color(line)
                .bg(color::card)
                .overflow_hidden()
                .child(view().w(stroke::FOCUS).bg(color::accent).style_when(move || !warn(), |s| s.hidden()))
                .child(
                    view()
                        .flex_1()
                        .gap(space::S1)
                        .p(space::S3)
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(space::S2)
                                .child(view().text_color(color::accent).style_when(move || !warn(), |s| s.hidden()).child(icon().glyph(IconGlyph::Alert).size(Size::Small)))
                                .child(typeset(text(props.title), text::LABEL).flex_shrink(1.0).uppercase().text_color(color::foreground)),
                        )
                        .child(typeset(text(props.body), text::BODY).text_color(color::muted_foreground)),
                ),
        )
}
