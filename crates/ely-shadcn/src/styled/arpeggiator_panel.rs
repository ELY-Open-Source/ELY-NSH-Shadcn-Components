//! 0335 ArpeggiatorPanel: the order, rate, range and gate of an arpeggio, drawn over its controls note by note as it plays.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    styled::{
        form::frame,
        icon::IconGlyph,
        knob::{KnobElement, knob, paint},
        look::{either, named, raised, says},
        segmented_control::segmented_control,
        text::typeset,
        toggle_button::{ToggleButtonVariant, toggle_button},
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of an [`ArpeggiatorPanel`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ArpeggiatorPanelVariant {
    /// In a card.
    #[default]
    Default,
    /// No card around it.
    Plain,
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
    /// The names of the octave knob, the gate knob and the latch button, then the headings of the modes and the rates.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ArpeggiatorPanelVariant>,
    /// The widest it gets, 320, 384 or 448 pt, and the size of its knobs.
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

/// The height of the preview.
const SCREEN: Points = px(space::S16.0 + space::S4.0);

/// The height of a note in the preview.
const NOTE: Points = space::S1_5;

/// The least gate, and its step.
const GATE: f32 = 0.05;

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

/// The preview redraws as the controls move and steps through the notes at the rate; latch keeps the arpeggio going.
#[component]
pub fn ArpeggiatorPanel(props: ArpeggiatorPanelProps, cx: Scope<ArpeggiatorPanelEvent>) -> impl IntoElement {
    let widest = move || match props.size.get() {
        Size::Small => space::S16 * 5.0,
        Size::Default => space::S16 * 6.0,
        Size::Large => space::S16 * 7.0,
    };
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let pick = move |i: usize, or: f32| props.values.with(|v| v.get(i).copied().unwrap_or(or));
    let (mode, rate, octaves, gate, latch) = (signal(0u32), signal(0u32), signal(1u32), signal(0.5f32), signal(false));
    effect(move || {
        mode.set(pick(0, 0.0) as u32 % 4);
        rate.set(pick(1, 1.0) as u32);
        octaves.set((pick(2, 1.0) as u32).clamp(1, 4));
        gate.set(pick(3, 0.5).max(GATE).min(1.0));
    });
    let paced = move || rate.get().min(props.rates.with(Vec::len).saturating_sub(1) as u32);
    let notes = move || pattern(mode.get(), octaves.get());
    let head = animated_value(0.0);
    effect(move || {
        let n = notes().len() as u32;
        let step_ms = 60000.0 / PREVIEW_BPM / 2f32.powi(paced() as i32);
        if reduce_motion() {
            head.set(0.0);
            return;
        }
        head.keyframes([Keyframe::new(0.0), Keyframe::new(n as f32)], KeyframeTiming::new(step_ms * n as f32).easing(motion::steps(n)).infinite());
    });
    let room = signal(0.0f32);
    let preview = move || {
        let seq = notes();
        let n = seq.len().max(1) as f32;
        let col = room.get() / n;
        let drawing = canvas(move || {
            let top = (octaves.get() * 12) as f32;
            let y = |semitone: u32| SCREEN.0 - space::S4.0 - semitone as f32 / top * (SCREEN.0 - space::S8.0);
            let lines = Painter::new().line_width(stroke::BORDER.0).stroke_color(paint(color::border()));
            let p = (0..=octaves.get()).fold(lines, |p, o| p.begin_path().move_to(0.0, y(o * 12)).line_to(room.get(), y(o * 12)).stroke());
            seq.iter().enumerate().fold(p, |p, (i, semitone)| {
                let at = i as f32;
                let sounds = head.interpolate(&[at - 0.01, at, at + 0.99, at + 1.0], &[0.0, 1.0, 1.0, 0.0]);
                let area = Bounds::new(Point::new(px(at * col) + stroke::LINE, px(y(*semitone)) - NOTE / 2.0), nsh_core::Size::new(px((col * gate.get() - stroke::LINE.0).max(NOTE.0)), NOTE));
                let bar = |p: Painter| p.begin_path().round_rect(area, NOTE / 2.0).fill();
                bar(bar(p.global_alpha(1.0).fill_color(paint(color::primary()))).global_alpha(&sounds).fill_color(paint(color::chart_1())))
            })
        });
        let step = view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(px(col)).bg(color::accent).bind_transform(TransformKind::TranslateX, &head.interpolate(&[0.0, n], &[0.0, n * col]));
        view().absolute().inset(space::S0).child(step).child(drawing.absolute().inset(space::S0)).into_element()
    };
    let screen = view()
        .relative()
        .h(SCREEN + stroke::BORDER * 2.0)
        .overflow_hidden()
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(raised)
        .on_layout(move |b: &Bounds<Points>| room.set((b.size.width - stroke::BORDER * 2.0).0))
        .child(dynamic(preview));
    let modes = move || segmented_control().label(move || either(word(3), || props.label.get())).items(props.modes).value(move || mode.get()).size(Size::Small).on_change(move |i: &u32| {
        mode.set(*i);
        cx.emit(ArpeggiatorPanelEvent::Mode(*i));
    });
    let rates = move || segmented_control().label(move || either(word(4), || props.label.get())).items(props.rates).value(paced).size(Size::Small).on_change(move |i: &u32| {
        rate.set(*i);
        cx.emit(ArpeggiatorPanelEvent::Rate(*i));
    });
    let dial = move |at: usize, knob: KnobElement, figure: Memo<SharedString>| {
        view()
            .flex_shrink(1.0)
            .items_center()
            .gap(space::S1)
            .child(knob.label(move || either(word(at), || props.label.get())).size(props.size))
            .child(named(move || word(at), move || typeset(text(move || word(at)).number_of_lines(1), text::LABEL).max_w(relative(1.0)).text_color(color::foreground)))
            .child(typeset(text(figure), text::BODY).tabular_nums().text_color(color::muted_foreground))
    };
    let range = knob().value(move || octaves.get() as f32).min(1.0).max(4.0).step(1.0).on_change(move |v: &f32| {
        let to = v.round() as u32;
        octaves.set(to);
        cx.emit(ArpeggiatorPanelEvent::Octaves(to));
    });
    let length = knob().value(move || gate.get()).min(GATE).max(1.0).step(GATE).on_change(move |v: &f32| {
        gate.set(*v);
        cx.emit(ArpeggiatorPanelEvent::Gate(*v));
    });
    let hold = move || toggle_button().label(move || word(2)).icon(Some(IconGlyph::Lock)).pressed(move || latch.get()).variant(ToggleButtonVariant::Outline).size(Size::Small).on_change(move |on: &bool| {
        latch.set(*on);
        cx.emit(ArpeggiatorPanelEvent::Latch(*on));
    });
    let dials = view()
        .flex_row()
        .flex_shrink(1.0)
        .max_w(relative(1.0))
        .gap(space::S6)
        .child(dial(0, range, computed(move || SharedString::from(octaves.get().to_string()))))
        .child(dial(1, length, computed(move || SharedString::from(format!("{:.0}%", gate.get() * 100.0)))));
    frame(view(), move || props.variant.get() == ArpeggiatorPanelVariant::Plain)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .self_start()
        .max_w(widest)
        .child(screen)
        .child(view().gap(space::S4).child(when(move || props.modes.with(|m| m.iter().any(|w| says(w))), modes)).child(when(move || props.rates.with(|r| r.iter().any(|w| says(w))), rates)))
        .child(view().flex_row().flex_wrap().items_center().justify_between().gap(space::S4).child(dials).child(named(move || word(2), hold)))
}
