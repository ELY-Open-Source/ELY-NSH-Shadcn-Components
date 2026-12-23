//! 0340 ClipLauncher: a track by scene grid of clips; a launched clip blinks until the bar line and then plays with a bar-long sweep, a scene key launches its whole row, and a stop key per track ends its clip at the bar (reference image 3 key strips, image 2 lamps).

use std::time::Duration;

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        icon::{IconGlyph, icon},
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`ClipLauncher`]; `paper` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ClipLauncherVariant {
    /// Bone slots, accent playing clips.
    #[default]
    Paper,
    /// Ink slots, signal playing clips.
    Ink,
}

/// The props of [`ClipLauncher`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ClipLauncherProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The track names, left to right.
    #[prop(default)]
    pub tracks: Prop<Vec<SharedString>>,
    /// The clip names, track by track and scene by scene within a track; an empty name is an empty slot.
    #[prop(default)]
    pub clips: Prop<Vec<SharedString>>,
    /// The scene key legend with `{n}`, the empty slot legend, and the spoken stop key with `{track}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The tempo in beats per minute; a bar is four beats.
    #[prop(default = 120.0)]
    pub tempo: Prop<f32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ClipLauncherVariant>,
    /// The slot height: 32, 40 or 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`ClipLauncher`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClipLauncherEvent {
    /// A clip started at the bar line.
    #[args(track, scene)]
    Launch(u32, u32),
    /// A track stopped at the bar line.
    #[args(track)]
    Stop(u32),
}

/// A queued change for a track: a scene to launch, or a stop.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Cue {
    Launch(u32),
    Stop,
}

/// A clip launcher: a press queues a clip, a scene row or a stop; queued changes land on the next bar.
#[component]
pub fn ClipLauncher(props: ClipLauncherProps, cx: Scope<ClipLauncherEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S7.0,
        Size::Default => space::S8.0,
        Size::Large => space::S8.0 + space::S4.0,
    };
    let ink = move || props.variant.get() == ClipLauncherVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let tracks = move || props.tracks.with(Vec::len).max(1);
    let scenes = move || props.clips.with(Vec::len).div_ceil(tracks());
    let clip = move |t: usize, s: usize| props.clips.with(|c| c.get(t * scenes() + s).cloned().unwrap_or_default());
    let track = move |t: usize| props.tracks.with(|n| n.get(t).cloned().unwrap_or_default());
    let (playing, cues) = (signal(Vec::<Option<u32>>::new()), signal(Vec::<Option<Cue>>::new()));
    let cue = move |t: usize, c: Cue| {
        cues.update(|q| {
            q.resize(q.len().max(t + 1), None);
            q[t] = Some(c);
        });
    };
    let bar_ms = move || 4.0 * 60000.0 / props.tempo.get().clamp(20.0, 300.0);
    let (sweep, blink) = (animated_value(0.0), animated_value(1.0));
    effect(move || {
        let ms = bar_ms();
        if !reduce_motion() {
            sweep.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(ms).easing(motion::LINEAR).infinite());
            blink.keyframes([Keyframe::new(1.0), Keyframe::at(0.5, 0.2), Keyframe::new(1.0)], KeyframeTiming::new(ms / 4.0).easing(motion::steps(2)).infinite());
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
                        Some(Cue::Launch(s)) => {
                            p[t] = Some(*s);
                            cx.emit(ClipLauncherEvent::Launch(t as u32, *s));
                        }
                        Some(Cue::Stop) => {
                            p[t] = None;
                            cx.emit(ClipLauncherEvent::Stop(t as u32));
                        }
                        None => {}
                    }
                }
            });
        });
    });
    let lit = move || if ink() { color::signal() } else { color::accent() };
    let slot = move |t: usize, s: usize| {
        let empty = move || clip(t, s).is_empty();
        let on = move || playing.with(|p| p.get(t).copied().flatten() == Some(s as u32));
        let waiting = move || cues.with(|q| q.get(t).copied().flatten() == Some(Cue::Launch(s as u32)));
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(if empty() { word(1) } else { clip(t, s) }))
            .selected(on)
            .disabled(empty)
            .on_press(move || cue(t, Cue::Launch(s as u32)))
            .relative()
            .flex_row()
            .items_center()
            .gap(space::S1)
            .px(space::S2)
            .h(move || touch_height(px(tall())))
            .overflow_hidden()
            .rounded(radius::KEY)
            .border(stroke::HAIRLINE)
            .border_color(move || if on() || waiting() { lit() } else if ink() { color::inverse_line() } else { color::foreground() })
            .bg(move || if empty() { color::hatch() } else if ink() { color::inverse() } else { color::card() })
            .focus_visible(|st| st.border(stroke::FOCUS).border_color(color::ring))
            .child(dynamic(move || {
                (!empty()).then(|| {
                    view()
                        .text_color(move || if on() || waiting() { lit() } else { color::muted_foreground() })
                        .bind_opacity(&blink.interpolate(&[0.2, 1.0], &[if waiting() { 0.2 } else { 1.0 }, 1.0]))
                        .child(icon().glyph(IconGlyph::Play).size(Size::Small))
                })
            }))
            .child(typeset(text(move || if empty() { word(1) } else { clip(t, s) }), text::MICRO).number_of_lines(1).flex_1().text_color(move || if empty() { color::muted_foreground() } else if ink() { color::inverse_foreground() } else { color::foreground() }))
            .child(dynamic(move || on().then(|| view().absolute().left(space::S0).right(space::S0).bottom(space::S0).h(stroke::BORDER).bg(lit).origin_left().bind_transform(TransformKind::ScaleX, &sweep))))
    };
    let stop = move |t: usize| {
        let waiting = move || cues.with(|q| q.get(t).copied().flatten() == Some(Cue::Stop));
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(SharedString::from(word(2).replace("{track}", &track(t)))))
            .on_press(move || cue(t, Cue::Stop))
            .items_center()
            .justify_center()
            .h(touch_height(size::CONTROL_SMALL))
            .rounded(radius::KEY)
            .border(stroke::HAIRLINE)
            .border_color(color::foreground)
            .text_color(move || if waiting() { color::destructive() } else { color::foreground() })
            .focus_visible(|st| st.border(stroke::FOCUS).border_color(color::ring))
            .child(view().bind_opacity(&blink.interpolate(&[0.2, 1.0], &[if waiting() { 0.2 } else { 1.0 }, 1.0])).child(icon().glyph(IconGlyph::Stop).size(Size::Small)))
    };
    let scene = move |s: usize| {
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(SharedString::from(word(0).replace("{n}", &(s + 1).to_string()))))
            .on_press(move || {
                for t in 0..tracks() {
                    if !clip(t, s).is_empty() {
                        cue(t, Cue::Launch(s as u32));
                    }
                }
            })
            .items_center()
            .justify_center()
            .px(space::S2)
            .h(move || touch_height(px(tall())))
            .rounded(radius::KEY)
            .border(stroke::BORDER)
            .border_color(color::foreground)
            .focus_visible(|st| st.border_color(color::ring))
            .child(typeset(text(move || word(0).replace("{n}", &(s + 1).to_string())), text::MICRO).text_color(color::foreground))
    };
    let grid = move || {
        let (nt, ns) = (tracks(), scenes());
        view()
            .flex_row()
            .gap(space::S1)
            .children((0..nt).map(move |t| {
                view()
                    .flex_1()
                    .gap(space::S1)
                    .child(typeset(text(move || track(t)), text::MICRO).number_of_lines(1).text_color(color::muted_foreground))
                    .children((0..ns).map(move |s| slot(t, s)))
                    .child(stop(t))
                    .into_element()
            }))
            .child(view().gap(space::S1).child(view().h(text::MICRO.line_height)).children((0..ns).map(scene)))
            .into_element()
    };
    view().role(AccessibilityRole::Group).label(props.label).w_full().child(dynamic(grid))
}
