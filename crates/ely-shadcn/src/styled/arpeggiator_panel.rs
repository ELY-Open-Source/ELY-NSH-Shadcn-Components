//! 0335 ArpeggiatorPanel: mode and rate selectors, an octave detent knob and a gate knob over a live preview; the preview redraws the arpeggio and a playhead steps through it at the rate (reference image 4 knob row, image 5 graticule).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        knob::{KnobVariant, knob},
        segmented_control::{SegmentedControlVariant, segmented_control},
        stepped_knob::{SteppedKnobVariant, stepped_knob},
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of an [`ArpeggiatorPanel`]; `panel` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ArpeggiatorPanelVariant {
    /// Bone panel, ink controls.
    #[default]
    Panel,
    /// Ink panel, light controls.
    Ink,
}

/// The props of [`ArpeggiatorPanel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ArpeggiatorPanelProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The up, down, up-down and random mode names.
    #[prop(default)]
    pub modes: Prop<Vec<SharedString>>,
    /// The note rate names, slowest first.
    #[prop(default)]
    pub rates: Prop<Vec<SharedString>>,
    /// The mode, the rate, the octave count 1 to 4, and the gate 0 to 1.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// The octave knob, gate knob and latch key legends.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ArpeggiatorPanelVariant>,
    /// The panel scale.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What an [`ArpeggiatorPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ArpeggiatorPanelEvent {
    /// Another mode was chosen.
    #[args(index)]
    Mode(u32),
    /// Another rate was chosen.
    #[args(index)]
    Rate(u32),
    /// The octave count changed.
    #[args(count)]
    Octaves(u32),
    /// The gate changed.
    #[args(gate)]
    Gate(f32),
    /// Latch turned on or off.
    #[args(on)]
    Latch(bool),
}

/// The chord the preview arpeggiates, in semitones.
const TRIAD: [u32; 3] = [0, 4, 7];
/// The preview tempo; a quarter is one beat.
const PREVIEW_BPM: f32 = 120.0;

/// The preview's semitone per step for `mode` over `octaves`.
fn pattern(mode: u32, octaves: u32) -> Vec<u32> {
    let up: Vec<u32> = (0..octaves).flat_map(|o| TRIAD.iter().map(move |n| o * 12 + n)).collect();
    match mode {
        1 => up.iter().rev().copied().collect(),
        2 => up.iter().copied().chain(up.iter().rev().skip(1).take(up.len().saturating_sub(2)).copied()).collect(),
        3 => (0..up.len()).map(|i| up[(i * 7 + 3) % up.len()]).collect(),
        _ => up,
    }
}

/// An arpeggiator, narrowing to the width given: the selectors and knobs set the pattern; the latch key holds it.
#[component]
pub fn ArpeggiatorPanel(props: ArpeggiatorPanelProps, cx: Scope<ArpeggiatorPanelEvent>) -> impl IntoElement {
    let wide = move || match props.size.get() {
        Size::Small => space::S9.0 * 3.0,
        Size::Default => space::S9.0 * 4.0,
        Size::Large => space::S9.0 * 5.0,
    };
    let ink = move || props.variant.get() == ArpeggiatorPanelVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let pick = move |i: usize, or: f32| props.values.with(|v| v.get(i).copied().unwrap_or(or));
    let (mode, rate, octaves, gate, latch) = (signal(0u32), signal(0u32), signal(1u32), signal(0.5f32), signal(false));
    effect(move || {
        mode.set(pick(0, 0.0) as u32 % 4);
        rate.set(pick(1, 1.0) as u32);
        octaves.set((pick(2, 1.0) as u32).clamp(1, 4));
        gate.set(pick(3, 0.5).clamp(0.05, 1.0));
    });
    let notes = move || pattern(mode.get(), octaves.get());
    let head = animated_value(0.0);
    effect(move || {
        let n = notes().len() as u32;
        let step_ms = 60000.0 / PREVIEW_BPM / 2f32.powi(rate.get() as i32);
        if reduce_motion() {
            head.set(0.0);
            return;
        }
        head.keyframes([Keyframe::new(0.0), Keyframe::new(n as f32)], KeyframeTiming::new(step_ms * n as f32).easing(motion::steps(n)).infinite());
    });
    let preview = move || canvas(move || {
        let (seq, w, g) = (notes(), wide(), gate.get());
        let h = space::S9.0;
        let (n, top) = (seq.len().max(1) as f32, (octaves.get() * 12) as f32);
        let col = w / n;
        let line = if ink() { color::inverse_line() } else { color::border() };
        let mut p = Painter::new().stroke_color(nsh_core::prelude::color(line)).line_width(stroke::HAIRLINE.0);
        for o in 0..=octaves.get() {
            let y = h - (o * 12) as f32 / top * (h - space::S2.0) - space::S1.0;
            p = p.begin_path().move_to(0.0, y).line_to(w, y).stroke();
        }
        p = p.fill_color(nsh_core::prelude::color(if ink() { color::inverse_accent() } else { color::foreground() }));
        for (i, semitone) in seq.iter().enumerate() {
            let y = h - *semitone as f32 / top * (h - space::S2.0) - space::S2.0;
            p = p.fill_rect(i as f32 * col + stroke::HAIRLINE.0, y, (col * g - stroke::BORDER.0).max(stroke::BORDER.0), space::S1.0);
        }
        p
    })
    .absolute()
    .inset(space::S0);
    let screen = move || {
        let n = notes().len().max(1) as f32;
        let col = wide() / n;
        view()
            .relative()
            .w(px(wide()))
            .h(space::S9)
            .overflow_hidden()
            .rounded(radius::KEY)
            .border(stroke::HAIRLINE)
            .border_color(move || if ink() { color::inverse_line() } else { color::foreground() })
            .child(view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(px(col)).bg(color::hatch).bind_transform(TransformKind::TranslateX, &head.interpolate(&[0.0, n], &[0.0, n * col])))
            .child(preview())
            .into_element()
    };
    let caption = move |i: usize| typeset(text(move || word(i)), text::MICRO).text_color(move || if ink() { color::inverse_foreground() } else { color::muted_foreground() });
    let hold = state_transition(nsh_base::button())
        .accessibility_label(move || Some(word(2)))
        .selected(latch)
        .on_press(move || {
            let on = !latch.get_untracked();
            latch.set(on);
            cx.emit(ArpeggiatorPanelEvent::Latch(on));
        })
        .flex_row()
        .items_center()
        .gap(space::S1)
        .px(space::S2)
        .h(touch_height(size::CONTROL_SMALL))
        .rounded(radius::KEY)
        .border(stroke::HAIRLINE)
        .border_color(move || if ink() { color::inverse_line() } else { color::foreground() })
        .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
        .child(view().size(space::S2).rounded(radius::PILL).bg(move || if latch.get() { color::signal() } else { color::led_off() }))
        .child(caption(2));
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .self_start()
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .min_h(auto())
        .gap(space::S3)
        .p(space::S3)
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(move || if ink() { color::inverse() } else { color::foreground() })
        .bg(move || if ink() { color::inverse() } else { color::card() })
        .child(dynamic(screen))
        .child(
            segmented_control()
                .label(props.label)
                .items(props.modes)
                .value(Prop::bind(move || mode.get()))
                .variant(SegmentedControlVariant::Solid)
                .size(Size::Small)
                .on_change(move |i: &u32| {
                    mode.set(*i);
                    cx.emit(ArpeggiatorPanelEvent::Mode(*i));
                }),
        )
        .child(
            segmented_control()
                .label(props.label)
                .items(props.rates)
                .value(Prop::bind(move || rate.get()))
                .size(Size::Small)
                .on_change(move |i: &u32| {
                    rate.set(*i);
                    cx.emit(ArpeggiatorPanelEvent::Rate(*i));
                }),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_end()
                .gap(space::S4)
                .child(
                    view().items_center().gap(space::S1).child(
                        stepped_knob()
                            .label(Prop::bind(move || word(0)))
                            .positions(Prop::bind(move || (1..=4).map(|o: u32| SharedString::from(o.to_string())).collect::<Vec<_>>()))
                            .value(Prop::bind(move || octaves.get() - 1))
                            .variant(Prop::bind(move || if ink() { SteppedKnobVariant::Inverse } else { SteppedKnobVariant::Outline }))
                            .size(props.size)
                            .on_change(move |i: &u32| {
                                octaves.set(i + 1);
                                cx.emit(ArpeggiatorPanelEvent::Octaves(i + 1));
                            }),
                    ),
                )
                .child(
                    view().items_center().gap(space::S1).child(
                        knob()
                            .label(Prop::bind(move || word(1)))
                            .value(Prop::bind(move || gate.get()))
                            .min(0.05)
                            .max(1.0)
                            .step(0.05)
                            .variant(Prop::bind(move || if ink() { KnobVariant::Inverse } else { KnobVariant::Outline }))
                            .size(props.size)
                            .on_change(move |g: &f32| {
                                gate.set(*g);
                                cx.emit(ArpeggiatorPanelEvent::Gate(*g));
                            }),
                    ),
                )
                .child(hold),
        )
}
