//! 0118 StepIndicator: where a process stands, square stops on a ticked track whose vermilion fill draws to the current stop; done stops fill ink, the current one pulses (reference image 2 sequencer steps, image 7 progress tracks).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::text::typeset,
    tokens::{color, motion, space, stroke, text},
};

/// The look of a [`StepIndicator`]; `stops` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum StepIndicatorVariant {
    /// Square stops with the step names under them.
    #[default]
    Stops,
    /// Numbered keys, the names hidden on screen and kept for screen readers.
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
    /// The stop side: 12, 8 or 16 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Ruler ticks between two stops.
const TICKS: usize = 4;

/// Stops on a track; the fill draws to the current stop over `SLOW` and the current stop pulses over `PULSE`.
#[component]
pub fn StepIndicator(props: StepIndicatorProps) -> impl IntoElement {
    let (value, variant) = (props.value, props.variant);
    let count = move || props.items.with(Vec::len).max(1);
    let numbered = move || variant.get() == StepIndicatorVariant::Numbered;
    let stop = move || match (props.size.get(), numbered()) {
        (_, true) => space::S5,
        (Size::Small, _) => space::S2,
        (Size::Default, _) => space::S3,
        (Size::Large, _) => space::S4,
    };
    let fill = animated_value(0.0);
    effect(move || {
        let span = (count() - 1).max(1) as f32;
        animate(&fill, (value.get() as f32).min(span) / span, motion::SLOW, motion::OUT);
    });
    let beat = animated_value(1.0);
    if !reduce_motion() {
        beat.keyframes([Keyframe::new(1.0), Keyframe::new(0.35), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).infinite());
    }
    let step = move |name: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let at = move || index.get() as u32;
        let state = move || {
            if at() < value.get() {
                props.complete.get()
            } else if at() == value.get() {
                props.current.get()
            } else {
                props.upcoming.get()
            }
        };
        view()
            .flex_grow(1.0)
            .basis(space::S0)
            .items_center()
            .gap(space::S2)
            .accessible(true)
            .label(move || {
                props.step_label.with(|l| {
                    l.replace("{n}", &(at() + 1).to_string())
                        .replace("{total}", &count().to_string())
                        .replace("{name}", &name.get())
                        .replace("{state}", &state())
                })
            })
            .child(
                view()
                    .size(stop)
                    .items_center()
                    .justify_center()
                    .border(stroke::BORDER)
                    .border_color(move || if at() <= value.get() { color::foreground() } else { color::border() })
                    .bg(move || {
                        if at() < value.get() {
                            color::primary()
                        } else if at() == value.get() {
                            color::accent()
                        } else {
                            color::background()
                        }
                    })
                    .text_color(move || if at() < value.get() { color::primary_foreground() } else { color::foreground() })
                    .child(dynamic(move || numbered().then(|| typeset(text(move || format!("{}", at() + 1)), text::LABEL))))
                    .child(dynamic(move || (at() == value.get() && !numbered()).then(|| view().size(space::S1).bg(color::accent_foreground).bind_opacity(&beat)))),
            )
            .child(dynamic(move || (!numbered()).then(|| typeset(text(name).number_of_lines(1), text::MICRO).uppercase().text_color(move || if at() <= value.get() { color::foreground() } else { color::muted_foreground() }))))
    };
    let wide = signal(0.0_f32);
    let inset = move || px(wide.get() / (2.0 * count() as f32));
    view()
        .role(AccessibilityRole::List)
        .relative()
        .w_full()
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(
            view()
                .absolute()
                .top(space::S0)
                .left(inset)
                .right(inset)
                .h(stop)
                .child(
                    canvas(move || {
                        let (w, h, gaps) = (wide.get() - 2.0 * inset().0, stop().0, (count() - 1).max(1));
                        let mut p = Painter::new().fill_color(nsh_core::prelude::color(color::border())).fill_rect(0.0, (h - stroke::BORDER.0) / 2.0, w, stroke::BORDER.0);
                        for i in 0..gaps * TICKS {
                            let x = w * i as f32 / (gaps * TICKS) as f32;
                            p = p.fill_rect(x, h / 2.0 + stroke::BORDER.0, stroke::HAIRLINE.0, space::S1.0);
                        }
                        p
                    })
                    .absolute()
                    .inset(space::S0),
                )
                .child(
                    view()
                        .absolute()
                        .left(space::S0)
                        .right(space::S0)
                        .top(move || px((stop().0 - stroke::BORDER.0) / 2.0))
                        .h(stroke::BORDER)
                        .bg(color::accent)
                        .origin_left()
                        .bind_transform(TransformKind::ScaleX, &fill),
                ),
        )
        .child(view().flex_row().child(each(props.items, SharedString::clone, step)))
}
