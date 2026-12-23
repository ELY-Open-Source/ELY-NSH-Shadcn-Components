//! 0060 Heading: a numbered section title whose rule draws out to the edge, a page title over a heavy rule, or a dot-matrix mark (reference image 1 SECTION 01 headers, image 2 title blocks).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    motion::animate,
    styled::text::{measure, typeset},
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`Heading`]; `section` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum HeadingVariant {
    /// An ink cell with the number, the title, a hairline to the edge ending in a tick (image 1 SECTION 01).
    #[default]
    Section,
    /// A grotesk page title, the number at the right, a heavy rule under both (image 2 title block).
    Title,
    /// The dot-matrix display face, the number raised in vermilion (image 1 DISPLAY).
    Display,
}

/// The props of [`Heading`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HeadingProps {
    /// The title; screen readers hear it as a heading.
    pub text: Prop<SharedString>,
    /// The number beside it; empty shows none.
    #[prop(default)]
    pub index: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<HeadingVariant>,
}

/// A heading whose rule draws from the left over `EMPHASIS` when it mounts.
#[component]
pub fn Heading(props: HeadingProps) -> impl IntoElement {
    let draw = animated_value(0.0);
    animate(&draw, 1.0, motion::EMPHASIS, motion::OUT);
    let numbered = move || !props.index.with(|i| i.is_empty());
    let body = dynamic(move || match props.variant.get() {
        HeadingVariant::Section => view()
            .flex_row()
            .items_center()
            .gap(space::S3)
            .child(numbered().then(|| typeset(text(props.index), text::LABEL).px(space::S2).rounded(radius::KEY).bg(color::foreground).text_color(color::background)))
            .child(typeset(text(props.text).number_of_lines(1), text::TITLE).flex_shrink(1.0).text_color(color::foreground))
            .child(
                view()
                    .flex_grow(1.0)
                    .flex_row()
                    .items_center()
                    .origin_left()
                    .bind_transform(TransformKind::ScaleX, &draw)
                    .child(view().flex_grow(1.0).h(stroke::HAIRLINE).bg(color::foreground))
                    .child(view().w(stroke::HAIRLINE).h(space::S3).bg(color::foreground)),
            )
            .into_element(),
        HeadingVariant::Title => view()
            .gap(space::S2)
            .child(
                view()
                    .flex_row()
                    .items_end()
                    .justify_between()
                    .gap(space::S3)
                    .child(typeset(text(props.text), text::H1).flex_shrink(1.0).text_color(color::foreground))
                    .child(numbered().then(|| typeset(text(props.index), text::LABEL).text_color(color::muted_foreground))),
            )
            .child(view().w_full().h(stroke::BORDER).bg(color::foreground).origin_left().bind_transform(TransformKind::ScaleX, &draw))
            .into_element(),
        HeadingVariant::Display => {
            let room = signal(f32::INFINITY);
            let fit = computed(move || {
                let need = props.text.with(|t| t.split_whitespace().map(|w| measure(w, text::DISPLAY)).fold(0.0, f32::max));
                if room.get() + 0.5 >= need { 1.0 } else { room.get() / need }
            });
            view()
                .flex_row()
                .flex_wrap()
                .items_start()
                .gap(space::S1)
                .on_layout(move |frame: &Bounds<Points>| room.set(frame.size.width.0))
                .child(
                    typeset(text(props.text), text::DISPLAY)
                        .text_size(move || text::DISPLAY.size * fit.get())
                        .line_height(move || text::DISPLAY.line_height * fit.get())
                        .flex_shrink(1.0)
                        .min_w(auto())
                        .max_w(relative(1.0))
                        .text_color(color::foreground),
                )
                .child(numbered().then(|| typeset(text(props.index), text::LABEL).text_color(color::accent).bind_opacity(&draw)))
                .into_element()
        }
    });
    view().accessible(true).role(AccessibilityRole::Header).label(props.text).max_w(relative(1.0)).flex_shrink(1.0).min_h(auto()).child(body)
}
