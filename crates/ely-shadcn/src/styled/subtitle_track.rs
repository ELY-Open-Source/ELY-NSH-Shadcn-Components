//! 0241 SubtitleTrack: a caption track picker over the cue at the playhead, set on an ink plate that rises in at each cue, or the whole transcript with the current cue ruled vermilion (reference image 7 chart panel tags, image 5 log rows).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{scrubber::clock, segmented_control::segmented_control, text::typeset},
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`SubtitleTrack`]; `overlay` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SubtitleTrackVariant {
    /// The cue at the playhead on an ink plate.
    #[default]
    Overlay,
    /// Every cue, the current one ruled; a press seeks to it.
    Transcript,
}

/// The props of [`SubtitleTrack`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SubtitleTrackProps {
    /// What screen readers call the picker.
    pub label: Prop<SharedString>,
    /// The first choice: no captions.
    #[prop(default)]
    pub off: Prop<SharedString>,
    /// The caption tracks.
    #[prop(default)]
    pub tracks: Prop<Vec<SharedString>>,
    /// The chosen track's cues.
    #[prop(default)]
    pub cues: Prop<Vec<SharedString>>,
    /// Each cue's start, in seconds.
    #[prop(default)]
    pub times: Prop<Vec<f64>>,
    /// The playhead, in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// The chosen choice: 0 is off, then the tracks.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SubtitleTrackVariant>,
}

/// What a [`SubtitleTrack`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SubtitleTrackEvent {
    /// Another choice: 0 is off, then the tracks.
    #[args(index)]
    Select(u32),
    /// A transcript cue was pressed: its start.
    #[args(value)]
    Seek(f64),
}

/// The picker the arrow keys walk; the plate or the ruled row follows the playhead.
#[component]
pub fn SubtitleTrack(props: SubtitleTrackProps, cx: Scope<SubtitleTrackEvent>) -> impl IntoElement {
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let current = computed(move || props.times.with(|t| t.iter().rposition(|start| *start <= props.at.get())));
    let cue = move |i: usize| props.cues.with(|c| c.get(i).cloned().unwrap_or_default());
    let picker = segmented_control()
        .label(props.label)
        .items(Prop::bind(move || std::iter::once(props.off.get()).chain(props.tracks.get()).collect::<Vec<_>>()))
        .value(chosen)
        .on_change(move |i: &u32| {
            chosen.set(*i);
            cx.emit(SubtitleTrackEvent::Select(*i));
        });
    let plate = dynamic(move || {
        let Some(i) = current.get().filter(|_| chosen.get() > 0) else {
            return view().h(touch_height(space::S7)).into_element();
        };
        let rise = animated_value(0.0);
        animate(&rise, 1.0, motion::BASE, motion::OUT);
        view()
            .min_h(touch_height(space::S7))
            .items_center()
            .justify_end()
            .child(
                typeset(text(cue(i)), text::INPUT)
                    .text_center()
                    .px(space::S2)
                    .py(space::S1)
                    .rounded(radius::KEY)
                    .bg(color::inverse)
                    .text_color(color::inverse_foreground)
                    .bind_opacity(&rise)
                    .bind_transform(TransformKind::TranslateY, &rise.interpolate(&[0.0, 1.0], &[space::S2.0, 0.0])),
            )
            .into_element()
    });
    let transcript = dynamic(move || {
        view().gap(space::S0).children((0..props.cues.with(Vec::len)).map(move |i| {
            let here = move || current.get() == Some(i);
            let past = move || current.get().is_some_and(|c| i < c);
            let start = move || props.times.with(|t| t.get(i).copied().unwrap_or_default());
            state_transition(nsh_base::button())
                .accessibility_label(move || Some(cue(i)))
                .on_press(move || cx.emit(SubtitleTrackEvent::Seek(start())))
                .min_h(touch_height(space::S7))
                .flex_row()
                .items_start()
                .gap(space::S3)
                .py(space::S2)
                .px(space::S2)
                .border_l(stroke::BORDER)
                .border_color(move || if here() { color::accent() } else { color::border() })
                .bg(move || if here() { color::muted() } else { AdaptiveColor::TRANSPARENT })
                .hover(|s| s.bg(color::muted))
                .focus_visible(|s| s.border_color(color::ring))
                .child(typeset(text(move || SharedString::from(clock(start()))), text::MICRO).pt(space::S1).text_color(move || if here() { color::accent() } else { color::muted_foreground() }))
                .child(typeset(text(cue(i)), text::BODY).flex_1().text_color(move || if past() { color::muted_foreground() } else { color::foreground() }))
        }).collect::<Vec<_>>())
    });
    view()
        .gap(space::S2)
        .child(picker)
        .child(view().child(plate).style_when(move || props.variant.get() != SubtitleTrackVariant::Overlay, |s| s.hidden()))
        .child(view().child(transcript).style_when(move || props.variant.get() != SubtitleTrackVariant::Transcript, |s| s.hidden()))
}
