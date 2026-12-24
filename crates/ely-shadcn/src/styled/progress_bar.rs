//! 0077 ProgressBar: how far a task is, on a thin rounded track; its end may be unknown.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::spring,
    styled::{look::says, text::typeset, text_field::caption},
    tokens::{color, motion, opacity, radius, space, text},
};

/// The look of a [`ProgressBar`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ProgressBarVariant {
    /// A track filled up to the value.
    #[default]
    Default,
    /// The track cut into twenty steps, for a share of an allowance.
    Segments,
    /// The end is not known: a stretch of the track slides along it; screen readers hear no value.
    Indeterminate,
}

/// The props of [`ProgressBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressBarProps {
    /// What is in progress, above the track; screen readers name the bar by it.
    pub label: Prop<SharedString>,
    /// How far it is, 0 to 100.
    #[prop(default)]
    pub value: Prop<f64>,
    /// The readout across from the label: `{value}` is the whole percent; empty shows none.
    #[prop(default)]
    pub format: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ProgressBarVariant>,
    /// The track: 4, 8 or 12 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The steps of the segments look.
const STEPS: usize = 20;

/// The share of the track that slides while the end is unknown.
const STRETCH: f32 = 0.4;

/// The track's weight at `size`.
fn weight(size: Size) -> Points {
    match size {
        Size::Small => space::S1,
        Size::Default => space::S2,
        Size::Large => space::S3,
    }
}

/// `value` held to 0 to 100; no number is no progress.
pub(crate) fn held(value: f64) -> f64 {
    if value.is_nan() { 0.0 } else { value.clamp(0.0, 100.0) }
}

/// The whole percent `value` reads as: 0 only before the start and 100 only at the end.
pub(crate) fn percent(value: f64) -> f64 {
    match held(value) {
        begun if begun > 0.0 && begun < 100.0 => begun.round().clamp(1.0, 99.0),
        end => end,
    }
}

/// A progress bar; the fill springs to each new value.
#[component]
pub fn ProgressBar(props: ProgressBarProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let endless = move || variant.get() == ProgressBarVariant::Indeterminate;
    let share = move || (held(props.value.get()) / 100.0) as f32;
    let fill = animated_value(untracked(share));
    effect(move || spring(&fill, share(), motion::GENTLE));
    let rail = move || view().w_full().h(move || weight(size.get())).rounded(radius::FULL).overflow_hidden().bg(|| color::primary().opacity(opacity::REST));
    let track = dynamic(move || match variant.get() {
        ProgressBarVariant::Default => rail().child(view().size_full().bg(color::primary).origin_left().bind_transform(TransformKind::ScaleX, &fill)),
        ProgressBarVariant::Segments => {
            let step = |i: usize| {
                let filled = fill.interpolate(&[i as f32 / STEPS as f32, (i + 1) as f32 / STEPS as f32], &[0.0, 1.0]);
                rail().flex_1().child(view().size_full().bg(color::primary).origin_left().bind_transform(TransformKind::ScaleX, &filled))
            };
            view().w_full().flex_row().gap(space::S0_5).children((0..STEPS).map(step).collect::<Vec<_>>())
        }
        ProgressBarVariant::Indeterminate if reduce_motion() => rail().child(view().size_full().bg(|| color::primary().opacity(opacity::DISABLED))),
        ProgressBarVariant::Indeterminate => {
            let (at, length) = (animated_value(0.0), animated_value(0.0));
            at.keyframes([Keyframe::new(-STRETCH), Keyframe::new(1.0)], KeyframeTiming::new(motion::TICK + motion::EMPHASIS).easing(motion::STANDARD).infinite());
            rail()
                .on_layout(move |frame: &Bounds<Points>| length.set(frame.size.width.0))
                .child(view().w(relative(STRETCH)).h_full().rounded(radius::FULL).bg(color::primary).bind_transform(TransformKind::TranslateX, &at.mul(&length)))
        }
    });
    let readout = move || SharedString::from(props.format.with(|f| f.replace("{value}", &percent(props.value.get()).to_string())));
    let read = move || !endless() && props.format.with(|f| says(f));
    nsh_base::progress()
        .value(move || percent(props.value.get()) as f32)
        .indeterminate(endless)
        .accessibility_label(move || Some(props.label.get()))
        .track_style(|s| s.hidden())
        .gap(space::S2)
        .flex_shrink(1.0)
        .min_h(auto())
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(space::S4)
                .child(caption(text(props.label).number_of_lines(1)).flex_shrink(1.0))
                .child(dynamic(move || read().then(|| typeset(text(readout).number_of_lines(1), text::BODY).max_w(relative(0.5)).tabular_nums().text_color(color::muted_foreground)))),
        )
        .child(track)
}
