//! 0241 SubtitleTrack: the choice of a caption language, with the caption of the moment or the whole transcript under it.

use nsh_core::{AccessibilityCurrent, TransformKind, element::linked_signal, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{look::{ringed, says, told}, scrubber::{clock, placed}, segmented_control::segmented_control, text::typeset},
    tokens::{color, motion, radius, size, space, text},
};

/// The look of a [`SubtitleTrack`]; `overlay` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SubtitleTrackVariant {
    /// The caption of the moment as it stands on a video.
    #[default]
    Overlay,
    /// Every caption with its time, the current one shaded; a press on one seeks to it.
    Transcript,
}

/// The props of [`SubtitleTrack`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SubtitleTrackProps {
    /// The label over the choice of language.
    pub label: Prop<SharedString>,
    /// The first choice: no captions.
    #[prop(default)]
    pub off: Prop<SharedString>,
    /// The languages; empty shows no choice.
    #[prop(default)]
    pub tracks: Prop<Vec<SharedString>>,
    /// The captions of the chosen language, in order.
    #[prop(default)]
    pub cues: Prop<Vec<SharedString>>,
    /// Where each caption starts, in seconds, in order; it stands until the next one, and one without a time is words alone in the transcript.
    #[prop(default)]
    pub times: Prop<Vec<f64>>,
    /// The position in the video, in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// The choice: 0 is off, 1 the first language; the control keeps what is chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SubtitleTrackVariant>,
}

/// What a [`SubtitleTrack`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SubtitleTrackEvent {
    /// Another choice: 0 is off, 1 the first language.
    #[args(index)]
    Select(u32),
    /// A caption of the transcript was pressed: where it starts, in seconds.
    #[args(value)]
    Seek(f64),
}

/// The arrow keys go through the choices; each caption fades in as its time comes.
#[component]
pub fn SubtitleTrack(props: SubtitleTrackProps, cx: Scope<SubtitleTrackEvent>) -> impl IntoElement {
    let chosen = linked_signal(move || props.value.get());
    // Each start as it is shown, sought and compared: none where there is no such time.
    let starts = computed(move || props.times.with(|t| t.iter().map(|start| (*start < f64::INFINITY).then(|| start.max(0.0))).collect::<Vec<_>>()));
    let current = computed(move || {
        let at = placed(props.at.get(), 0.0);
        starts.with(|s| s.iter().rposition(|start| start.is_some_and(|start| start <= at)))
    });
    let cue = move |i: usize| props.cues.with(|c| c.get(i).cloned().unwrap_or_default());
    let choice = move || {
        segmented_control()
            .label(props.label)
            .items(Prop::bind(move || std::iter::once(props.off.get()).chain(props.tracks.get()).collect::<Vec<_>>()))
            .value(Prop::bind(move || chosen.get()))
            .on_change(move |i: &u32| {
                chosen.set(*i);
                cx.emit(SubtitleTrackEvent::Select(*i));
            })
    };
    let shown = computed(move || current.get().filter(|_| chosen.get() > 0).map(cue).filter(|c| says(c)));
    let caption = move || {
        // Its room stays, so that nothing under it moves between two captions.
        view().min_h(text::BODY.line_height + space::S1_5 * 2.0).items_center().child(dynamic(move || {
            shown.get().map(|words| {
                let come = animated_value(0.0);
                animate(&come, 1.0, motion::BASE, motion::OUT);
                typeset(text(words), text::BODY)
                    .max_w(relative(1.0))
                    .text_center()
                    .px(space::S3)
                    .py(space::S1_5)
                    .rounded(radius::MD)
                    .bg(color::foreground)
                    .text_color(color::background)
                    .bind_opacity(&come)
                    .bind_transform(TransformKind::TranslateY, &come.interpolate(&[0.0, 1.0], &[space::S1.0, 0.0]))
            })
        }))
    };
    let line = move |i: usize| {
        let here = move || current.get() == Some(i);
        let start = starts.with(|s| s.get(i).copied().flatten());
        let tone = move || if start.is_some() && current.get().is_some_and(|c| i < c) { color::muted_foreground() } else { color::foreground() };
        let words = typeset(text(move || cue(i)), text::BODY).flex_1().text_color(tone).style_when(here, |s| s.font_weight(FontWeight(text::LABEL.weight)));
        let Some(start) = start else {
            return view().flex_row().px(space::S2).py(space::S2).child(words).into_element();
        };
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(cue(i)))
            .accessibility_state(move || AccessibilityState { current: here().then_some(AccessibilityCurrent::True), ..AccessibilityState::default() })
            .on_press(move || cx.emit(SubtitleTrackEvent::Seek(start)))
            .min_h(touch_height(size::CONTROL))
            .flex_row()
            .items_start()
            .gap(space::S3)
            .px(space::S2)
            .py(space::S2)
            .rounded(radius::MD)
            .bg(move || if here() { color::accent() } else { AdaptiveColor::TRANSPARENT })
            .hover(|s| s.bg(color::accent))
            .focus_visible(ringed)
            .child(typeset(text(clock(start)), text::CAPTION).line_height(text::BODY.line_height).tabular_nums().text_color(color::muted_foreground))
            .child(words)
            .into_element()
    };
    let told = told(props.cues);
    let transcript = move || view().gap(space::S0_5).children(told.get().into_iter().map(line));
    view()
        .gap(space::S4)
        .child(dynamic(move || props.tracks.with(|t| t.iter().any(|t| says(t))).then(choice)))
        .child(dynamic(move || if props.variant.get() == SubtitleTrackVariant::Transcript { transcript() } else { caption() }))
}
