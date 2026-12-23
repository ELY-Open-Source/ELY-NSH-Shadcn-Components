//! 0010 LoadingButton: Button's look that takes no presses while its work runs, three dots pulsing after the label (reference image 2 PROCESSING ●●●).

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_slop,
    styled::button::{ButtonVariant, colors, face, height},
    tokens::{dot, motion, radius, space, stroke},
};

/// The look of a [`LoadingButton`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LoadingButtonVariant {
    /// Bone fill, ink border.
    #[default]
    Outline,
    /// Ink fill.
    Primary,
    /// Accent fill.
    Accent,
}

/// The props of [`LoadingButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LoadingButtonProps {
    /// The label, shown upper case.
    pub label: Prop<SharedString>,
    /// Its work runs: no presses, the dots pulse, screen readers hear it dimmed.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LoadingButtonVariant>,
    /// The height: 32, 40 or 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`LoadingButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoadingButtonEvent {
    /// It was pressed while not loading.
    Press,
}

/// The dots after the label.
const DOTS: u32 = 3;
/// A dot's opacity between pulses.
const DIM: f32 = 0.3;

/// A press target that, while `loading`, shows three dots pulsing one after another (still under reduce motion).
#[component]
pub fn LoadingButton(props: LoadingButtonProps, cx: Scope<LoadingButtonEvent>) -> impl IntoElement {
    let variant = props.variant;
    let look = move || match variant.get() {
        LoadingButtonVariant::Outline => ButtonVariant::Outline,
        LoadingButtonVariant::Primary => ButtonVariant::Primary,
        LoadingButtonVariant::Accent => ButtonVariant::Accent,
    };
    let width = signal(px(0.0));
    let dot = move |i: u32| {
        let pulse = animated_value(1.0);
        effect(move || {
            if !props.loading.get() || reduce_motion() {
                pulse.set(1.0);
                return;
            }
            pulse.keyframes(
                [Keyframe::new(DIM), Keyframe::new(1.0), Keyframe::new(DIM)],
                KeyframeTiming::new(motion::PULSE).delay(motion::PULSE * i as f32 / DOTS as f32).infinite(),
            );
        });
        view().size(dot::DIAMETER).rounded(radius::PILL).bg(move || colors(look()).2).bind_opacity(&pulse)
    };
    let button = nsh_base::button()
        .disabled(props.loading)
        .hit_slop(move || touch_slop(nsh_core::Size::new(width.get(), height(props.size.get()))))
        .on_press(move || cx.emit(LoadingButtonEvent::Press))
        .flex_row()
        .items_center()
        .justify_center()
        .h(move || height(props.size.get()));
    face(button, look)
        .disabled_style(|s| s.bg(move || colors(look()).0).border(stroke::BORDER).border_solid().border_color(move || colors(look()).1).text_color(move || colors(look()).2))
        .child(
        view()
            .h_full()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .px(move || if props.size.get() == Size::Small { space::S3 } else { space::S4 })
            .on_layout(move |bounds: &Bounds<Points>| width.set(bounds.size.width + stroke::BORDER + stroke::BORDER))
            .child(text(props.label).number_of_lines(1))
            .child(dynamic(move || {
                props.loading.get().then(|| view().flex_row().gap(space::S1).children((0..DOTS).map(dot)))
            })),
    )
}
