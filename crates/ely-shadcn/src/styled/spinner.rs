//! 0076 Spinner: something is under way: a turning arc, or quiet bars or dots.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    styled::icon::{IconGlyph, icon, side},
    tokens::{color, motion, radius},
};

/// The look of a [`Spinner`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SpinnerVariant {
    /// An arc that turns, in the text color around it.
    #[default]
    Default,
    /// Three bars that rise one after another.
    Bars,
    /// Three dots that light up one after another.
    Dots,
}

/// The props of [`Spinner`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpinnerProps {
    /// What screen readers say: what is under way.
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SpinnerVariant>,
    /// The side: 16, 20 or 24 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The bars or dots of the quiet looks.
const PARTS: usize = 3;

/// The share of the side one of them takes across.
const PART: f32 = 0.2;

/// How low a bar sinks, and how faint a dot gets.
const LOW: f32 = 0.3;

/// A spinner; it stands still while motion is reduced.
#[component]
pub fn Spinner(props: SpinnerProps) -> impl IntoElement {
    let side = move || side(props.size.get());
    let beat = |part: usize| {
        let beat = animated_value(1.0);
        if !reduce_motion() {
            let timing = KeyframeTiming::new(motion::TICK).delay(motion::FAST * part as f32).easing(motion::STANDARD).infinite();
            beat.keyframes([Keyframe::new(LOW), Keyframe::new(1.0), Keyframe::new(LOW)], timing);
        }
        beat
    };
    let row = move || view().size(side).flex_row().items_center().justify_between();
    let body = dynamic(move || match props.variant.get() {
        SpinnerVariant::Default => view().style_when(|| !reduce_motion(), |s| s.animate_spin()).child(icon().glyph(IconGlyph::Loader).size(props.size)),
        SpinnerVariant::Bars => {
            let bar = |part| view().w(relative(PART)).h_full().rounded(radius::FULL).bg(color::foreground).bind_transform(TransformKind::ScaleY, &beat(part));
            row().children((0..PARTS).map(bar).collect::<Vec<_>>())
        }
        SpinnerVariant::Dots => {
            let dot = |part| view().w(relative(PART)).aspect_square().rounded(radius::FULL).bg(color::foreground).bind_opacity(&beat(part));
            row().children((0..PARTS).map(dot).collect::<Vec<_>>())
        }
    });
    view().accessible(true).role(AccessibilityRole::Progressbar).label(props.label).self_start().child(body)
}
