//! 0314 PadGrid: a field of drum pads in banks, the pads of another bank sliding in from its side.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    styled::{
        crossfader::choice,
        drum_pad::board,
        look::{choices, says},
        text::fill,
    },
    tokens::{motion, space},
};

/// The look of a [`PadGrid`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PadGridVariant {
    /// Raised pads in the card color.
    #[default]
    Default,
    /// Pads in the primary color.
    Filled,
}

/// The props of [`PadGrid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PadGridProps {
    /// What screen readers call the grid.
    pub label: Prop<SharedString>,
    /// The pads' names, four to a row; every bank has the same ones.
    #[prop(default)]
    pub pads: Prop<Vec<SharedString>>,
    /// The banks' names; none shows no choice.
    #[prop(default)]
    pub banks: Prop<Vec<SharedString>>,
    /// What screen readers call a pad, with `{name}` and `{bank}`, then the line under the pads: `{value}` is how hard the last one was hit, 1 to 127.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PadGridVariant>,
    /// The pads' height: 48, 64 or 96 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`PadGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PadGridEvent {
    /// A pad was hit: its index counted on through the banks, and how hard, 1 to 127.
    #[args(pad, velocity)]
    Hit(u32, u32),
    /// Another bank was chosen: its index.
    #[args(index)]
    Bank(u32),
}

/// How far the pads of another bank slide in.
const SLIDE: f32 = space::S4.0;

/// Pads as [`DrumPad`](crate::DrumPad)'s, the same in every bank; a hit reports the bank's index times the number of pads, plus the pad's.
#[component]
pub fn PadGrid(props: PadGridProps, cx: Scope<PadGridEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let chosen = signal(0_usize);
    let offered = choices(props.banks);
    // The bank chosen, or the last one with a name before it.
    let bank = computed(move || offered.with(|o| o.iter().rev().find(|b| b.0 <= chosen.get()).or(o.first()).map_or(0, |b| b.0)));
    let slide = animated_value(0.0);
    let pick = move |at: usize| {
        let i = offered.with_untracked(|o| o[at].0);
        let from = bank.get();
        if i == from {
            return;
        }
        chosen.set(i);
        if !reduce_motion() {
            slide.keyframes([Keyframe::new(if i > from { SLIDE } else { -SLIDE }), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
        }
        cx.emit(PadGridEvent::Bank(i as u32));
    };
    let spoken = move |name: SharedString| {
        let bank = props.banks.with(|b| b.get(bank.get()).cloned().unwrap_or_default());
        fill(&word(0), &[("name", &name), ("bank", &bank)])
    };
    let hit = move |pad: u32, velocity: u32| {
        let before = bank.get() as u32 * props.pads.with(Vec::len) as u32;
        cx.emit(PadGridEvent::Hit(before + pad, velocity));
    };
    let pads = board(props.pads, move || word(1), spoken, move || props.variant.get() == PadGridVariant::Filled, props.size, hit);
    let field = view().bind_transform(TransformKind::TranslateX, &slide).bind_opacity(&slide.interpolate(&[-SLIDE, 0.0, SLIDE], &[0.0, 1.0, 0.0])).child(pads);
    let banks = choice(move || props.label.get(), move || offered.with(|o| o.iter().map(|b| b.1.clone()).collect()), move || offered.with(|o| o.iter().position(|b| b.0 == bank.get()).unwrap_or(0)), pick);
    view().role(AccessibilityRole::Group).label(props.label).w_full().gap(space::S3).child(view().items_start().style_when(move || offered.with(Vec::is_empty), |s| s.hidden()).child(banks)).child(field)
}
