//! 0077 ProgressBar: a task's progress as a vermilion fill over a ruled track, twenty cells lit in turn, or a cell window scanning while the end is unknown (reference image 2 HOLDBUTTON PROGRESSIVE SEGMENTS, image 6 CONTEXTWINDOWMETER).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::{animate, state_transition},
    styled::{text::typeset, text_field::caption},
    tokens::{color, motion, space, stroke, text},
};

/// The look of a [`ProgressBar`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ProgressBarVariant {
    /// A vermilion fill that slides to the value, quarter ticks above it.
    #[default]
    Default,
    /// Twenty cells, lit up to the value (image 6 CONTEXTWINDOWMETER).
    Segments,
    /// The end is unknown: a window of lit cells scans along the track; screen readers hear no value.
    Indeterminate,
}

/// The props of [`ProgressBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressBarProps {
    /// What is in progress, above the track; screen readers name the bar by it.
    pub label: Prop<SharedString>,
    /// How far, 0 to 100.
    #[prop(default)]
    pub value: Prop<f64>,
    /// The readout at the right: `{value}` is the rounded percentage; empty shows none.
    #[prop(default)]
    pub format: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ProgressBarVariant>,
    /// The track height: 8, 4 or 12 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Cells of the cell and scan looks.
const CELLS: usize = 20;

/// The track height at `size`.
fn weight(size: Size) -> Points {
    match size {
        Size::Small => space::S1,
        Size::Default => space::S2,
        Size::Large => space::S3,
    }
}

/// A progress bar; the fill moves to a new value over `SLOW`, the scan loops over `PULSE`.
#[component]
pub fn ProgressBar(props: ProgressBarProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let share = move || (props.value.get().clamp(0.0, 100.0) / 100.0) as f32;
    let fill = animated_value(share());
    effect(move || animate(&fill, share(), motion::SLOW, motion::OUT));
    let readout = move || SharedString::from(props.format.with(|f| f.replace("{value}", &format!("{:.0}", props.value.get().clamp(0.0, 100.0)))));
    let track = dynamic(move || {
        let h = weight(size.get());
        match variant.get() {
            ProgressBarVariant::Default => view()
                .gap(stroke::BORDER)
                .child(view().w_full().flex_row().justify_between().children((0..5).map(|_| view().w(stroke::BORDER).h(space::S1).bg(color::muted_foreground)).collect::<Vec<_>>()))
                .child(view().w_full().h(h).bg(color::muted).border(stroke::BORDER).border_color(color::border).child(view().size_full().bg(color::primary).origin_left().bind_transform(TransformKind::ScaleX, &fill)))
                .into_element(),
            ProgressBarVariant::Segments => view()
                .w_full()
                .flex_row()
                .gap(stroke::BORDER)
                .children((0..CELLS).map(|i| state_transition(view()).flex_grow(1.0).h(h).bg(move || if share() * CELLS as f32 > i as f32 { color::foreground() } else { color::muted() })).collect::<Vec<_>>())
                .into_element(),
            ProgressBarVariant::Indeterminate => view()
                .w_full()
                .flex_row()
                .gap(stroke::BORDER)
                .children(
                    (0..CELLS)
                        .map(|i| {
                            let lit = animated_value(0.15);
                            if !reduce_motion() {
                                lit.keyframes([Keyframe::new(1.0), Keyframe::new(0.15), Keyframe::new(0.15)], KeyframeTiming::new(motion::PULSE).delay(motion::PULSE * i as f32 / CELLS as f32).infinite());
                            }
                            view().flex_grow(1.0).h(h).bg(color::primary).bind_opacity(&lit)
                        })
                        .collect::<Vec<_>>(),
                )
                .into_element(),
        }
    });
    nsh_base::progress()
        .value(move || props.value.get().clamp(0.0, 100.0) as f32)
        .indeterminate(move || variant.get() == ProgressBarVariant::Indeterminate)
        .accessibility_label(move || Some(props.label.get()))
        .track_style(|s| s.h(space::S0).overflow_hidden())
        .gap(space::S2)
        .child(
            view()
                .flex_row()
                .justify_between()
                .items_end()
                .child(caption(text(props.label).number_of_lines(1)))
                .child(dynamic(move || (variant.get() != ProgressBarVariant::Indeterminate && !props.format.with(|f| f.is_empty())).then(|| typeset(text(readout), text::LABEL).text_color(color::foreground)))),
        )
        .child(track)
}
