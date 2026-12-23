//! 0242 Scrubber: a timeline rail; the buffered ground under a vermilion played fill, chapter gaps cut through both, a playhead that lifts a time tag while dragged (reference image 4 tape counters, image 3 0051 sliders).

use nsh_base::{SliderThumbContext, SliderValue};
use nsh_core::{PointerEvents, TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`Scrubber`]; `rail` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ScrubberVariant {
    /// One rail, the times at its ends.
    #[default]
    Rail,
    /// The rail cut at each chapter, the chapter under the playhead named above it.
    Chapters,
}

/// The props of [`Scrubber`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrubberProps {
    /// What screen readers call the rail.
    pub label: Prop<SharedString>,
    /// The playhead, in seconds.
    #[prop(default)]
    pub value: Prop<f64>,
    /// The length, in seconds.
    #[prop(default)]
    pub duration: Prop<f64>,
    /// How far it has loaded, in seconds.
    #[prop(default)]
    pub buffered: Prop<f64>,
    /// Each chapter's start, in seconds.
    #[prop(default)]
    pub marks: Prop<Vec<f64>>,
    /// Each chapter's name.
    #[prop(default)]
    pub chapters: Prop<Vec<SharedString>>,
    /// What screen readers say before the buffered time.
    #[prop(default)]
    pub buffer_label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ScrubberVariant>,
}

/// What a [`Scrubber`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScrubberEvent {
    /// A drag, press or key moved the playhead: the seconds asked for.
    #[args(value)]
    Seek(f64),
}

/// `seconds` as minutes:seconds, hours in front past the hour.
pub(crate) fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0).round() as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{:02}:{:02}", s / 60, s % 60) }
}

/// The playhead follows a drag natively; arrows step a second, Home and End jump to the ends; the buffered ground eases after the loader.
#[component]
pub fn Scrubber(props: ScrubberProps, cx: Scope<ScrubberEvent>) -> impl IntoElement {
    let at = signal(props.value.get_untracked());
    effect(move || at.set(props.value.get()));
    let dragging = signal(false);
    let length = move || props.duration.get().max(0.0);
    let loaded = animated_value(0.0);
    effect(move || {
        let span = length();
        animate(&loaded, if span > 0.0 { (props.buffered.get() / span).clamp(0.0, 1.0) as f32 } else { 0.0 }, motion::SLOW, motion::OUT);
    });
    let chapter = move || props.marks.with(|m| m.iter().rposition(|start| *start <= at.get()));
    let name = move || chapter().and_then(|i| props.chapters.with(|c| c.get(i).cloned())).unwrap_or_default();
    let readout = |e: Text| typeset(e, text::LABEL);
    let head = view()
        .flex_row()
        .items_end()
        .justify_between()
        .gap(space::S2)
        .child(readout(text(move || SharedString::from(clock(at.get())))).text_color(move || if dragging.get() { color::accent() } else { color::foreground() }))
        .child(typeset(text(move || if props.variant.get() == ScrubberVariant::Chapters { name() } else { SharedString::default() }), text::MICRO).uppercase().text_color(color::muted_foreground).number_of_lines(1))
        .child(readout(text(move || SharedString::from(format!("-{}", clock(length() - at.get()))))).text_color(color::muted_foreground));
    let rail = space::S1;
    let buffer = view()
        .absolute()
        .left(space::S0)
        .right(space::S0)
        .top(touch_height(space::S7) / 2.0 - rail / 2.0)
        .h(rail)
        .bg(color::muted_foreground)
        .opacity(0.4)
        .origin_left()
        .bind_transform(TransformKind::ScaleX, &loaded)
        .pointer_events(PointerEvents::None)
        .accessible(true)
        .label(move || SharedString::from(format!("{} {}", props.buffer_label.get(), clock(props.buffered.get()))));
    let gaps = dynamic(move || {
        let span = length();
        let starts = props.marks.get();
        let cut = props.variant.get() == ScrubberVariant::Chapters && span > 0.0;
        view()
            .absolute()
            .left(space::S0)
            .right(space::S0)
            .top(touch_height(space::S7) / 2.0 - rail)
            .h(rail * 2.0)
            .flex_row()
            .pointer_events(PointerEvents::None)
            .children((0..starts.len()).filter(|_| cut).map(|i| {
                let (start, end) = (starts[i], starts.get(i + 1).copied().unwrap_or(span).min(span));
                view().flex_grow((end - start).max(0.0) as f32).basis(space::S0).h_full().border_l(if i == 0 { space::S0 } else { stroke::BORDER }).border_color(color::background)
            }).collect::<Vec<_>>())
    });
    let control = nsh_base::slider()
        .value(move || Some(SliderValue::Single(at.get().min(length()))))
        .min(0.0)
        .max(move || length().max(f64::EPSILON))
        .step(1.0)
        .accessibility_label(move || Some(props.label.get()))
        .on_change(move |next: &SliderValue| {
            let seconds = next.end();
            dragging.set(true);
            at.set(seconds);
            cx.emit(ScrubberEvent::Seek(seconds));
        })
        .on_change_end(move |_: &SliderValue| dragging.set(false))
        .w_full()
        .track_style(|s| s.w_full().h(touch_height(space::S7)).justify_center())
        .indicator_style(move |s| s.h(rail).w_full().bg(AdaptiveColor::TRANSPARENT).border_b(stroke::HAIRLINE).border_color(color::border))
        .range_style(|s| s.bg(color::accent))
        .thumb_style(|s| state_transition(s.w(stroke::BORDER).h(space::S5).rounded(radius::NONE).items_center()))
        .thumb_class(Some(SharedString::from(format!("bg-foreground data-dragging:bg-accent focus-visible:outline-[{}px] focus-visible:outline-ring", stroke::BORDER.0))))
        .render_thumb(move |_: &SliderThumbContext| {
            let lift = animated_value(0.0);
            effect(move || animate(&lift, if dragging.get() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
            view()
                .size_full()
                .items_center()
                .child(view().absolute().top(-space::S1).size(space::S2).bg(move || if dragging.get() { color::accent() } else { color::foreground() }))
                .child(
                    readout(text(move || SharedString::from(clock(at.get()))))
                        .absolute()
                        .whitespace_nowrap()
                        .bottom(space::S6)
                        .px(space::S1)
                        .bg(color::accent)
                        .text_color(color::accent_foreground)
                        .bind_opacity(&lift)
                        .bind_transform(TransformKind::TranslateY, &lift.interpolate(&[0.0, 1.0], &[space::S1.0, 0.0])),
                )
        });
    view().w_full().gap(space::S1).child(head).child(view().relative().w_full().child(buffer).child(control).child(gaps))
}
