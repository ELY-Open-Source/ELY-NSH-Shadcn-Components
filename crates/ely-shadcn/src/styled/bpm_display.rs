//! 0326 BpmDisplay: a master tempo window; the segments read the tempo, a beat lamp flashes on every beat, the tap key sets the tempo from the last taps, and the sync lamp locks it to an external clock (reference image 4 readout window, image 2 lamp keys).

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        segment_display::{SegmentDisplayVariant, segment_display},
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`BpmDisplay`]; `led` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BpmDisplayVariant {
    /// Accent segments in an ink window.
    #[default]
    Led,
    /// Ink segments on a bone face.
    Lcd,
}

/// The props of [`BpmDisplay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BpmDisplayProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The tempo in beats per minute, 20 to 300.
    #[prop(default = 120.0)]
    pub value: Prop<f32>,
    /// The tap key's legend, the unit and the sync lamp's caption.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Whether an external clock drives the tempo; the tap key rests while it does.
    #[prop(default)]
    pub connected: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BpmDisplayVariant>,
    /// The digit height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`BpmDisplay`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BpmDisplayEvent {
    /// Taps set a new tempo.
    #[args(bpm)]
    Change(f32),
}

/// Taps averaged into a tempo.
const TAPS: usize = 4;
/// A gap longer than this in seconds starts a new tap run.
const GAP: f32 = 2.0;

/// A tempo display; the tap key or Space while it is focused taps the beat.
#[component]
pub fn BpmDisplay(props: BpmDisplayProps, cx: Scope<BpmDisplayEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let bpm = signal(props.value.get_untracked().clamp(20.0, 300.0));
    effect(move || bpm.set(props.value.get().clamp(20.0, 300.0)));
    let taps = signal(Vec::<nsh_core::time::Instant>::new());
    let tap = move || {
        let at = nsh_core::time::now();
        taps.update(|t| {
            if t.last().is_some_and(|&last| at.duration_since(last).as_secs_f32() > GAP) {
                t.clear();
            }
            t.push(at);
            if t.len() > TAPS + 1 {
                t.remove(0);
            }
        });
        let span = taps.with(|t| (t.len() > 1).then(|| (t[t.len() - 1].duration_since(t[0]).as_secs_f32(), t.len() - 1)));
        if let Some((secs, beats)) = span {
            let to = (60.0 * beats as f32 / secs).clamp(20.0, 300.0);
            log::info!(target: "ely::bpm", "tap tempo {to:.1} from {beats} beats");
            bpm.set(to);
            cx.emit(BpmDisplayEvent::Change(to));
        }
    };
    let beat = animated_value(0.0);
    effect(move || {
        let period = 60000.0 / bpm.get();
        if reduce_motion() {
            beat.set(0.0);
            return;
        }
        beat.keyframes([Keyframe::new(1.0), Keyframe::at(0.25, 0.0), Keyframe::new(0.0)], KeyframeTiming::new(period).easing(motion::LINEAR).infinite());
    });
    let key = state_transition(nsh_base::button())
        .accessibility_label(move || Some(word(0)))
        .disabled(props.connected)
        .on_press(tap)
        .items_center()
        .justify_center()
        .px(space::S3)
        .h(touch_height(size::CONTROL))
        .rounded(radius::SM)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .focus_visible(|s| s.border_color(color::ring))
        .child(typeset(text(move || word(0)), text::LABEL).text_color(move || if props.connected.get() { color::muted_foreground() } else { color::foreground() }));
    view()
        .flex_row()
        .items_center()
        .self_start()
        .gap(space::S3)
        .child(
            view()
                .relative()
                .child(
                    segment_display()
                        .label(props.label)
                        .value(move || SharedString::from(format!("{:5.1}", bpm.get())))
                        .unit(move || word(1))
                        .places(4)
                        .variant(move || if props.variant.get() == BpmDisplayVariant::Lcd { SegmentDisplayVariant::Lcd } else { SegmentDisplayVariant::Led })
                        .size(props.size),
                )
                .child(view().absolute().top(space::S1).right(space::S1).size(space::S2).rounded(radius::FULL).bg(color::primary).bind_opacity(&beat)),
        )
        .child(
            view()
                .gap(space::S2)
                .child(key)
                .child(view().flex_row().items_center().gap(space::S1).child(view().size(space::S2).rounded(radius::FULL).bg(move || if props.connected.get() { color::success() } else { color::muted() })).child(typeset(text(move || word(2)), text::CAPTION).text_color(color::muted_foreground))),
        )
}
