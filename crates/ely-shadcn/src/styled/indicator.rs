//! 0084 Indicator: a key with a count mark on its corner that pops when the count changes, or a lone vermilion dot (reference image 6 notification marks, image 2 keycaps).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of an [`Indicator`]'s mark; `count` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum IndicatorVariant {
    /// The count in a vermilion block; above the most it shows the most and a plus.
    #[default]
    Count,
    /// A vermilion dot, the count only read out.
    Dot,
}

/// The props of [`Indicator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IndicatorProps {
    /// The key's legend, shown upper case.
    pub label: Prop<SharedString>,
    /// The count; 0 hides the mark.
    #[prop(default)]
    pub count: Prop<u32>,
    /// The most the mark shows.
    #[prop(default = 99)]
    pub max: Prop<u32>,
    /// What screen readers hear after the legend: `{n}` is the count.
    #[prop(default)]
    pub announce: Prop<SharedString>,
    /// The mark's look.
    #[prop(default)]
    pub variant: Prop<IndicatorVariant>,
    /// The key height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What an [`Indicator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IndicatorEvent {
    /// The key was pressed.
    Press,
}

/// The key height at `size`.
fn key(size: Size) -> Points {
    match size {
        Size::Small => space::S5,
        Size::Default => space::S6,
        Size::Large => space::S7,
    }
}

/// A key and its mark; a new count springs the mark from zero.
#[component]
pub fn Indicator(props: IndicatorProps, cx: Scope<IndicatorEvent>) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let pop = animated_value(if props.count.get_untracked() > 0 { 1.0 } else { 0.0 });
    effect(move || {
        let n = props.count.get();
        if reduce_motion() {
            pop.set(if n > 0 { 1.0 } else { 0.0 });
        } else if n > 0 {
            pop.set(0.4);
            pop.spring(1.0, Spring::default());
        } else {
            pop.timing(0.0, motion::FAST, motion::IN);
        }
    });
    let shown = move || {
        let (n, most) = (props.count.get(), props.max.get());
        SharedString::from(if n > most { format!("{most}+") } else { n.to_string() })
    };
    let mark = dynamic(move || match variant.get() {
        IndicatorVariant::Count => typeset(text(shown), text::MICRO)
            .min_w(space::S4)
            .h(space::S4)
            .px(space::S1)
            .text_center()
            .rounded(radius::KEY)
            .bg(color::accent)
            .text_color(color::accent_foreground)
            .into_element(),
        IndicatorVariant::Dot => view().size(space::S2).rounded(radius::PILL).bg(color::accent).border(stroke::HAIRLINE).border_color(color::background).into_element(),
    });
    state_transition(nsh_base::button())
        .accessibility_label(move || Some(SharedString::from(format!("{} {}", props.label.get(), props.announce.with(|a| a.replace("{n}", &props.count.get().to_string()))).trim().to_string())))
        .on_press(move || cx.emit(IndicatorEvent::Press))
        .relative()
        .h(move || touch_height(key(size.get())))
        .flex_row()
        .items_center()
        .px(space::S3)
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .text_color(color::foreground)
        .hover(|s| s.bg(color::muted))
        .active(|s| s.bg(color::primary).text_color(color::primary_foreground))
        .focus_visible(|s| s.border_color(color::ring))
        .child(typeset(text(props.label).number_of_lines(1), text::LABEL))
        .child(view().absolute().top(-space::S2).right(-space::S2).bind_transform(TransformKind::Scale, &pop).bind_opacity(&pop).child(mark))
}
