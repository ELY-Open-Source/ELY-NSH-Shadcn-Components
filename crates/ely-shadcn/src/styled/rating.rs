//! 0054 Rating: a row of pads or rising bars that light one after another up to the chosen step, with a dot-matrix readout (reference image 4 PADGRID, image 2 HOLDBUTTON PROGRESSIVE SEGMENTS).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_min,
    motion::state_transition,
    styled::{text::typeset, text_field::caption},
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`Rating`]; `pads` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum RatingVariant {
    /// Square pads filling from the bottom (image 4 PADGRID).
    #[default]
    Pads,
    /// Bars rising step by step, a signal-strength meter.
    Bars,
}

/// The props of [`Rating`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RatingProps {
    /// The heading above the steps, shown upper case; screen readers name the group by it.
    pub label: Prop<SharedString>,
    /// How many steps are lit, 0 for none; the rating keeps what was chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// How many steps there are.
    #[prop(default = 5)]
    pub total: Prop<u32>,
    /// What screen readers call each step: `{n}` is its number, `{total}` the count.
    #[prop(default)]
    pub step: Prop<SharedString>,
    /// The readout after the steps: `{n}` lit of `{total}`; empty shows none.
    #[prop(default)]
    pub format: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<RatingVariant>,
    /// The pad side: 24, 16 or 32 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing; drawn gray.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Rating`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RatingEvent {
    /// Another step was chosen: how many are lit.
    Change(u32),
}

/// The pad side at `size`.
fn pad(size: Size) -> Points {
    match size {
        Size::Small => space::S4,
        Size::Default => space::S6,
        Size::Large => space::S8,
    }
}

/// A press or the arrow keys choose a step; the steps between the old and new value light or go dark in turn, `FAST` apart.
#[component]
pub fn Rating(props: RatingProps, cx: Scope<RatingEvent>) -> impl IntoElement {
    let (variant, size, disabled) = (props.variant, props.size, props.disabled);
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let before = signal(chosen.get_untracked());
    let bars = move || variant.get() == RatingVariant::Bars;
    let step = move |index: ReadSignal<usize>, _at: ReadSignal<usize>| {
        let lit = move || (index.get() as u32) < chosen.get();
        let fill = animated_value(if lit() { 1.0 } else { 0.0 });
        effect(move || {
            let to = if lit() { 1.0 } else { 0.0 };
            if reduce_motion() {
                fill.set(to);
                return;
            }
            let (from, i) = (before.get_untracked() as f32, index.get() as f32);
            let mut timing = Timing::new(motion::FAST, motion::OUT);
            timing.delay_ms = motion::FAST * if lit() { i - from } else { from - 1.0 - i }.max(0.0);
            fill.timing_with(to, timing);
        });
        let n = move || index.get() as u32 + 1;
        let high = move || {
            let side = pad(size.get());
            if bars() { side * (n() as f32 / props.total.get().max(1) as f32) + space::S1 } else { side }
        };
        let wide = move || if bars() { pad(size.get()) / 2.0 } else { pad(size.get()) };
        let ink = move || if disabled.get() { color::muted_foreground() } else { color::foreground() };
        state_transition(
            nsh_base::radio()
                .checked(move || chosen.get() == n())
                .disabled(disabled)
                .accessibility_label(move || {
                    Some(SharedString::from(props.step.with(|s| s.replace("{n}", &n().to_string()).replace("{total}", &props.total.get().to_string()))))
                })
                .on_change(move |_: &bool| {
                    before.set(chosen.get_untracked());
                    chosen.set(n());
                    cx.emit(RatingEvent::Change(n()));
                })
                .w(move || wide().max(touch_min()))
                .h(move || high().max(touch_min()))
                .items_center()
                .justify_end()
                .rounded(move || if bars() { radius::NONE } else { radius::SM })
                .border(stroke::BORDER)
                .border_color(AdaptiveColor::TRANSPARENT)
                .bg(move || if touch_min().0 > 0.0 { AdaptiveColor::TRANSPARENT } else { color::card() })
                .hover(|s| s.bg(color::muted))
                .focus_visible(|s| s.border_color(color::ring))
                .child(
                    view()
                        .relative()
                        .w(wide)
                        .h(high)
                        .rounded(move || if bars() { radius::NONE } else { radius::SM })
                        .border(stroke::BORDER)
                        .border_color(ink)
                        .overflow_hidden()
                        .child(
                            view()
                                .absolute()
                                .left(space::S0)
                                .right(space::S0)
                                .top(space::S0)
                                .bottom(space::S0)
                                .bg(move || if disabled.get() { color::muted_foreground() } else { color::primary() })
                                .origin_bottom()
                                .bind_transform(TransformKind::ScaleY, &fill),
                        ),
                ),
        )
    };
    let readout = move || SharedString::from(props.format.with(|f| f.replace("{n}", &chosen.get().to_string()).replace("{total}", &props.total.get().to_string())));
    view().gap(space::S2).child(caption(text(props.label).number_of_lines(1))).child(
        view()
            .flex_row()
            .items_end()
            .gap(space::S3)
            .child(
                nsh_base::radio_group()
                    .accessibility_label(move || Some(props.label.get()))
                    .flex_row()
                    .items_end()
                    .gap(move || if touch_min().0 > 0.0 { space::S0 } else if bars() { space::S1 } else { space::S2 })
                    .child(each(move || (0..props.total.get() as usize).collect::<Vec<_>>(), |i: &usize| *i, step)),
            )
            .child(typeset(text(readout), text::LABEL).accessibility_elements_hidden(true).text_color(move || if disabled.get() { color::muted_foreground() } else { color::foreground() })),
    )
}
