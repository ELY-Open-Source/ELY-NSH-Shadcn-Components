//! 0340 ClipLauncher: clips by track and scene, launched one by one or a whole scene at once, each starting with the next bar.

use std::time::Duration;

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    styled::{
        button::{ButtonVariant, face},
        icon::{IconGlyph, icon},
        icon_button::{IconButtonVariant, icon_button},
        look::{either, named, says},
        metronome::tempo,
        text::{fill, typeset},
    },
    tokens::{color, motion, opacity, size, space, stroke, text},
};

/// The look of a [`ClipLauncher`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ClipLauncherVariant {
    /// Clips with a border.
    #[default]
    Outline,
    /// Clips with a quiet fill.
    Secondary,
}

/// The props of [`ClipLauncher`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ClipLauncherProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The track names, left to right.
    #[prop(default)]
    pub tracks: Prop<Vec<SharedString>>,
    /// The clip names, track by track and scene by scene within a track; an empty name is an empty place.
    #[prop(default)]
    pub clips: Prop<Vec<SharedString>>,
    /// The scene buttons' name with `{n}`, the word in an empty place, and what screen readers call a stop button, with `{track}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The tempo in beats per minute; a bar is four beats.
    #[prop(default = 120.0)]
    pub tempo: Prop<f32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ClipLauncherVariant>,
    /// The height of a clip: 32, 40 or 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`ClipLauncher`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClipLauncherEvent {
    /// A clip started with the bar.
    #[args(track, scene)]
    Launch(u32, u32),
    /// A track stopped with the bar.
    #[args(track)]
    Stop(u32),
}

/// A queued change for a track: a scene to launch, or a stop.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Cue {
    Launch(u32),
    Stop,
}

/// The least width of a track; where they do not fit, they scroll.
const TRACK: Points = px(space::S16.0 + space::S12.0 + space::S2.0);

/// The mark of what waits for the bar blinks on the beat; a clip that plays fills once a bar.
#[component]
pub fn ClipLauncher(props: ClipLauncherProps, cx: Scope<ClipLauncherEvent>) -> impl IntoElement {
    let tall = move || {
        touch_height(match props.size.get() {
            Size::Small => space::S8,
            Size::Default => space::S10,
            Size::Large => space::S12,
        })
    };
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    // Clips without a track name stand on one nameless track.
    let tracks = move || props.tracks.with(Vec::len).max(usize::from(props.clips.with(|c| !c.is_empty())));
    let scenes = move || props.clips.with(Vec::len).div_ceil(tracks().max(1));
    let clip = move |t: usize, s: usize| props.clips.with(|c| c.get(t * scenes() + s).filter(|_| s < scenes()).filter(|w| says(w)).cloned().unwrap_or_default());
    let track = move |t: usize| props.tracks.with(|n| n.get(t).filter(|w| says(w)).cloned().unwrap_or_default());
    let (playing, cues) = (signal(Vec::<Option<u32>>::new()), signal(Vec::<Option<Cue>>::new()));
    let cue = move |t: usize, c: Cue| {
        cues.update(|q| {
            q.resize(q.len().max(t + 1), None);
            q[t] = Some(c);
        });
    };
    let queued = move |t: usize, c: Cue| cues.with(|q| q.get(t).copied().flatten() == Some(c));
    let bar_ms = move || 4.0 * 60000.0 / tempo(props.tempo.get());
    let (sweep, blink) = (animated_value(0.0), animated_value(1.0));
    effect(move || {
        let ms = bar_ms();
        if !reduce_motion() {
            sweep.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(ms).easing(motion::LINEAR).infinite());
            blink.keyframes([Keyframe::new(1.0), Keyframe::at(0.5, opacity::LOW), Keyframe::new(1.0)], KeyframeTiming::new(ms / 4.0).easing(motion::steps(2)).infinite());
        }
        set_interval(Duration::from_millis(ms as u64), move || {
            let due = cues.get_untracked();
            if due.iter().all(Option::is_none) {
                return;
            }
            cues.set(Vec::new());
            playing.update(|p| {
                p.resize(p.len().max(due.len()), None);
                for (t, c) in due.iter().enumerate() {
                    match c {
                        Some(Cue::Launch(s)) if !untracked(move || clip(t, *s as usize)).is_empty() => {
                            p[t] = Some(*s);
                            cx.emit(ClipLauncherEvent::Launch(t as u32, *s));
                        }
                        Some(Cue::Stop) if t < untracked(tracks) => {
                            p[t] = None;
                            cx.emit(ClipLauncherEvent::Stop(t as u32));
                        }
                        _ => {}
                    }
                }
            });
        });
    });
    // The opacity of a mark: that of the blink while it waits, else full.
    let shown = move |waiting: Memo<bool>| {
        let waits = animated_value(0.0);
        effect(move || waits.set(if waiting.get() { 1.0 } else { 0.0 }));
        waits.mul(&blink.sub(1.0)).add(1.0)
    };
    let place = move |t: usize, s: usize| {
        let empty = move || clip(t, s).is_empty();
        let on = move || !empty() && playing.with(|p| p.get(t).copied().flatten() == Some(s as u32));
        let name = move || if empty() { word(1) } else { clip(t, s) };
        let waiting = computed(move || queued(t, Cue::Launch(s as u32)));
        let button = nsh_base::button()
            .accessibility_label(move || Some(name()))
            .selected(on)
            .disabled(empty)
            .on_press(move || cue(t, Cue::Launch(s as u32)))
            .relative()
            .flex_row()
            .items_center()
            .gap(space::S1_5)
            .px(space::S2_5)
            .h(tall)
            .overflow_hidden();
        let look = move || match (empty(), props.variant.get()) {
            (true, _) => ButtonVariant::Ghost,
            (false, ClipLauncherVariant::Outline) => ButtonVariant::Outline,
            (false, ClipLauncherVariant::Secondary) => ButtonVariant::Secondary,
        };
        let ran = move || view().absolute().left(space::S0).right(space::S0).origin_left().bg(color::primary).bind_transform(TransformKind::ScaleX, &sweep);
        let run = move || view().absolute().inset(space::S0).child(ran().top(space::S0).bottom(space::S0).opacity(opacity::TINT)).child(ran().bottom(space::S0).h(stroke::LINE));
        let mark = move || view().text_color(move || if on() || waiting.get() { color::foreground() } else { color::muted_foreground() }).bind_opacity(&shown(waiting)).child(icon().glyph(IconGlyph::Play).size(Size::Small));
        face(button, look)
            .style_when(empty, |s| s.bg(color::muted))
            .style_when(move || on() || waiting.get(), |s| s.bg(color::accent).border_color(color::primary))
            .child(dynamic(move || on().then(run)))
            .child(dynamic(move || (!empty()).then(mark)))
            .child(named(name, move || text(name).number_of_lines(1).flex_1()))
    };
    let stop = move |t: usize| {
        let waiting = computed(move || queued(t, Cue::Stop));
        let button = icon_button().glyph(IconGlyph::Stop).label(move || either(fill(&word(2), &[("track", &track(t))]), || props.label.get())).variant(IconButtonVariant::Ghost).size(Size::Small).on_press(move || cue(t, Cue::Stop));
        // The launcher's scroller cuts what reaches out of the row.
        view().h(touch_height(size::CONTROL_SMALL)).items_center().justify_center().bind_opacity(&shown(waiting)).child(button)
    };
    let scene = move |s: usize| {
        let name = move || fill(&word(0), &[("n", &(s + 1).to_string())]);
        let button = nsh_base::button()
            .accessibility_label(move || Some(name()))
            .on_press(move || {
                for t in 0..tracks() {
                    if !clip(t, s).is_empty() {
                        cue(t, Cue::Launch(s as u32));
                    }
                }
            })
            .items_center()
            .justify_center()
            .px(space::S3)
            .min_w(touch_min())
            .h(tall);
        face(button, || ButtonVariant::Secondary).child(text(name).number_of_lines(1))
    };
    let title = move |words: Text| typeset(words.number_of_lines(1), text::LABEL).text_color(color::foreground);
    let grid = move || {
        let (nt, ns) = (tracks(), scenes());
        let column = move |t: usize| view().flex_1().min_w(TRACK).gap(space::S2).child(view().h(text::LABEL.line_height).child(named(move || track(t), move || title(text(move || track(t)))))).children((0..ns).map(move |s| view().accessibility_elements_hidden(move || clip(t, s).is_empty() && word(1).is_empty()).child(place(t, s)))).child(named(move || word(2), move || stop(t)));
        view()
            .flex_row()
            .w_full()
            .min_w((TRACK + space::S2) * (nt + 1) as f32)
            .p(stroke::RING)
            .gap(space::S2)
            .children((0..nt).map(column))
            .child(view().gap(space::S2).child(view().h(text::LABEL.line_height)).children((0..ns).map(move |s| named(move || word(0), move || scene(s)))))
            .into_element()
    };
    view().role(AccessibilityRole::Group).label(props.label).w_full().child(scroll().horizontal().scrollbar(false).m(-stroke::RING).child(dynamic(grid)))
}
