//! 0126 ValidationSummary: every error of a form in one alert, each a link to its field.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        look::{named, ringed, says},
        text::typeset,
    },
    tokens::{color, motion, opacity, radius, space, stroke, text},
};

/// The look of a [`ValidationSummary`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ValidationSummaryVariant {
    /// A bordered box over the fields.
    #[default]
    Default,
    /// A tinted band across the top of a page.
    Banner,
}

/// The props of [`ValidationSummary`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ValidationSummaryProps {
    /// The heading; `{n}` is the number of errors, and empty shows none.
    pub heading: Prop<SharedString>,
    /// The errors, a line each; an empty text stands for a field without one, and without any error nothing shows.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The name of the field each error is about, in the same order.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// What screen readers call the summary.
    pub label: Prop<SharedString>,
    /// What screen readers say for an error's link, `{field}` its field or, when `fields` has none, the error; empty says the error.
    pub jump: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ValidationSummaryVariant>,
}

/// What a [`ValidationSummary`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ValidationSummaryEvent {
    /// An error was pressed: its index. Move the focus to its field.
    #[args(index)]
    Jump(u32),
}

/// An alert that fades in with the first error and reads itself out.
#[component]
pub fn ValidationSummary(props: ValidationSummaryProps, cx: Scope<ValidationSummaryEvent>) -> impl IntoElement {
    let errors = computed(move || props.items.with(|items| (0..items.len()).filter(|at| says(&items[*at])).collect::<Vec<_>>()));
    let count = move || errors.with(Vec::len);
    let banner = move || props.variant.get() == ValidationSummaryVariant::Banner;
    // The room around a line that makes it a touch target, taken back from the box under the last one.
    let pad = ((touch_height(text::BODY.line_height) - text::BODY.line_height) / 2.0).max(space::S0_5);
    let line = move |at: ReadSignal<usize>, _: ReadSignal<usize>| {
        let error = move || props.items.with(|items| items.get(at.get()).cloned().unwrap_or_default());
        let field = move || props.fields.with(|f| f.get(at.get()).cloned()).filter(|f| says(f)).unwrap_or_else(error);
        let link = nsh_base::link()
            .accessibility_label(move || Some(SharedString::from(props.jump.with(|j| j.replace("{field}", &field())))).filter(|l| says(l)))
            .on_press(move || cx.emit(ValidationSummaryEvent::Jump(at.get_untracked() as u32)))
            .group()
            .py(pad)
            .min_w(touch_min())
            .rounded(radius::SM)
            .focus_visible(ringed)
            .child(
                typeset(text(error), text::BODY)
                    .underline()
                    .underline_offset(space::S1)
                    .text_decoration_color(|| color::destructive().opacity(opacity::RING))
                    .group_hover(|s| s.text_decoration_color(color::destructive)),
            );
        state_transition(link)
    };
    let shown = move || count() > 0;
    when(shown, move || {
        let fade = animated_value(0.0);
        animate(&fade, 1.0, motion::BASE, motion::OUT);
        view()
            .role(AccessibilityRole::Alert)
            .label(props.label)
            .w_full()
            .flex_row()
            .gap(space::S3)
            .px(space::S4)
            .py(space::S3)
            .rounded(radius::LG)
            .border(stroke::BORDER)
            .border_color(|| color::destructive().opacity(opacity::RING))
            .bg(color::card)
            .text_color(color::destructive)
            .style_when(banner, |s| s.rounded(radius::NONE).border_x(space::S0).bg(|| color::destructive().opacity(opacity::TINT)))
            .bind_opacity(&fade)
            .child(view().h(text::LABEL.line_height).justify_center().child(icon().glyph(IconGlyph::Alert).variant(IconVariant::Destructive).size(Size::Small)))
            .child(
                view()
                    .flex_1()
                    .min_w(space::S0)
                    .items_start()
                    .mb(-pad)
                    .child(named(move || props.heading.get(), move || typeset(text(move || props.heading.with(|h| h.replace("{n}", &count().to_string()))), text::LABEL)))
                    .child(each(errors, |at: &usize| *at, line)),
            )
    })
}
