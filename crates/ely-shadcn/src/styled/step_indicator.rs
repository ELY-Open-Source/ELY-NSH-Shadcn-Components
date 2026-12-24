//! 0118 StepIndicator: where a process stands, a ring per step joined by a line that fills as steps are done.

use nsh_core::{AccessibilityCurrent, AccessibilityState, TransformKind, prelude::*};

use crate::{
    Size,
    motion::{animate, spring, state_transition},
    styled::{checkbox_group::mark, icon::IconGlyph, look::says, text::typeset},
    tokens::{TypeStyle, color, motion, radius, space, stroke, text},
};

/// The look of a [`StepIndicator`]; `stops` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum StepIndicatorVariant {
    /// The steps' names under their rings, a dot in the current one.
    #[default]
    Stops,
    /// The steps' numbers in their rings, the names for screen readers only.
    Numbered,
}

/// The props of [`StepIndicator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StepIndicatorProps {
    /// The steps' names, in order.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The current step's index; earlier ones are complete.
    #[prop(default)]
    pub value: Prop<u32>,
    /// What screen readers say for a step: `{n}`, `{total}`, `{name}` and `{state}`.
    pub step_label: Prop<SharedString>,
    /// The `{state}` of a step before the current one.
    pub complete: Prop<SharedString>,
    /// The `{state}` of the current step.
    pub current: Prop<SharedString>,
    /// The `{state}` of a step after the current one.
    pub upcoming: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<StepIndicatorVariant>,
    /// The ring's side: 20, 24 or 32 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The room between a ring and the line on either side of it.
const GAP: Points = space::S2;

/// Rings in equal columns; a check springs into each done one and the line to the next draws over `SLOW`.
#[component]
pub fn StepIndicator(props: StepIndicatorProps) -> impl IntoElement {
    let value = props.value;
    let count = move || props.items.with(Vec::len).max(1);
    let numbered = move || props.variant.get() == StepIndicatorVariant::Numbered;
    let side = move || match props.size.get() {
        Size::Small => space::S5,
        Size::Default => space::S6,
        Size::Large => space::S8,
    };
    let words = move || if props.size.get() == Size::Small { TypeStyle { weight: text::LABEL.weight, ..text::CAPTION } } else { text::LABEL };
    let wide = signal(0.0_f32);
    let column = move || wide.get() / count() as f32;
    let step = move |name: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let at = move || index.get() as u32;
        let (done, here) = (move || at() < value.get(), move || at() == value.get());
        let state = move || if done() { props.complete.get() } else if here() { props.current.get() } else { props.upcoming.get() };
        let level = |lit: bool| if lit { 1.0 } else { 0.0 };
        let (reached, dot) = (animated_value(level(untracked(|| done() || here()))), animated_value(level(untracked(here))));
        effect(move || animate(&reached, level(done() || here()), motion::SLOW, motion::OUT));
        effect(move || spring(&dot, level(here()), motion::SNAP));
        // The line from the ring before: it starts and ends `GAP` away from the two rings.
        let line = dynamic(move || {
            (at() > 0).then(|| {
                view()
                    .absolute()
                    .top(move || (side() - stroke::LINE) / 2.0)
                    .left(move || px(-column() / 2.0) + side() / 2.0 + GAP)
                    .w(move || px((column() - (side() + GAP * 2.0).0).max(0.0)))
                    .h(stroke::LINE)
                    .rounded(radius::FULL)
                    .overflow_hidden()
                    .bg(color::border)
                    .child(view().size_full().bg(color::primary).origin_left().bind_transform(TransformKind::ScaleX, &reached))
            })
        });
        let inside = dynamic(move || {
            if numbered() {
                typeset(text(move || (at() + 1).to_string()), words()).tabular_nums().style_when(move || !here(), |s| s.font_weight(FontWeight(text::BODY.weight))).opacity(move || if done() { 0.0_f32 } else { 1.0 }).into_element()
            } else {
                view().size(space::S2).rounded(radius::FULL).bg(color::primary).bind_transform(TransformKind::Scale, &dot).into_element()
            }
        });
        let ring = state_transition(view())
            .size(side)
            .items_center()
            .justify_center()
            .rounded(radius::FULL)
            .border(stroke::BORDER)
            .border_color(move || if done() || here() { color::primary() } else { color::input() })
            .bg(move || if done() { color::primary() } else { AdaptiveColor::TRANSPARENT })
            .text_color(move || if here() { color::foreground() } else { color::muted_foreground() })
            .child(inside)
            .child(view().absolute().items_center().justify_center().text_color(color::primary_foreground).child(mark(IconGlyph::Check, done)));
        view()
            .flex_1()
            .basis(space::S0)
            .items_center()
            .gap(space::S2)
            .accessible(true)
            .label(move || {
                props.step_label.with(|l| {
                    l.replace("{n}", &(at() + 1).to_string()).replace("{total}", &count().to_string()).replace("{name}", &name.get()).replace("{state}", &state())
                })
            })
            .accessibility_state(move || AccessibilityState { current: here().then_some(AccessibilityCurrent::Step), ..AccessibilityState::default() })
            .child(line)
            .child(ring)
            .child(dynamic(move || {
                (!numbered() && says(&name.get())).then(|| typeset(text(name).number_of_lines(1), words()).text_color(move || if done() || here() { color::foreground() } else { color::muted_foreground() }))
            }))
    };
    view()
        .role(AccessibilityRole::List)
        .w_full()
        .flex_row()
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(each(props.items, SharedString::clone, step))
}
