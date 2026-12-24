//! 0351 SampleSlicer: a sample cut into numbered slices by markers that a drag moves; a tap plays a slice.

use nsh_core::{PointerEvents, TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min, touch_slop},
    motion::{animate, state_transition},
    styled::{
        form::frame,
        knob::paint,
        look::{named, ringed, says},
        scrubber::{THUMB, clip},
        segmented_control::segmented_control,
        text::{fill, fill_or, typeset},
        waveform::bars,
    },
    tokens::{color, motion, opacity, radius, shadow, size, space, stroke, text},
};

/// The look of a [`SampleSlicer`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SampleSlicerVariant {
    /// In a card.
    #[default]
    Default,
    /// No card around it.
    Plain,
}

/// The props of [`SampleSlicer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SampleSlicerProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The sample's peaks, 0 to 1, evenly over its length.
    #[prop(default)]
    pub peaks: Prop<Vec<f32>>,
    /// The cut markers as shares of the sample, 0 to 1, each 1/64 at least from the next and from the ends.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// The sample's length in seconds, a day at most.
    #[prop(default = 2.0)]
    pub duration: Prop<f32>,
    /// The snap mode names: grid, then transient.
    #[prop(default)]
    pub modes: Prop<Vec<SharedString>>,
    /// The slice name with `{n}`, the marker name with `{n}`, and the count with `{n}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SampleSlicerVariant>,
    /// The height of the peaks: 64, 96 or 128 pt; the numbers under them take 24 pt more.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`SampleSlicer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SampleSlicerEvent {
    /// A slice was auditioned, from 0.
    #[args(slice)]
    Play(u32),
    /// A marker moved to a share of the sample.
    #[args(marker, share)]
    Move(u32, f32),
    /// The snap mode changed.
    #[args(index)]
    Mode(u32),
}

/// Grid snap divisions across the sample.
const GRID: f32 = 16.0;
/// The smallest rise between neighbouring peaks that counts as a transient.
const ONSET: f32 = 0.2;
/// One arrow-key step of a marker, as a share of the sample.
const NUDGE: f32 = 1.0 / 64.0;

/// The room under the peaks for the slices' numbers.
const FOOT: Points = space::S6;

/// `share` moved to the nearest grid line (mode 0) or the nearest transient in `peaks` (mode 1).
fn snap(share: f32, mode: u32, peaks: &[f32]) -> f32 {
    if mode == 0 || peaks.len() < 2 {
        return (share * GRID).round() / GRID;
    }
    let onsets = (1..peaks.len()).filter(|&i| peaks[i] - peaks[i - 1] >= ONSET).map(|i| i as f32 / peaks.len() as f32);
    onsets.min_by(|a, b| (a - share).abs().total_cmp(&(b - share).abs())).unwrap_or(share)
}

/// The `cuts` in order that leave every slice at least [`NUDGE`] long.
fn apart(mut cuts: Vec<f32>) -> Vec<f32> {
    cuts.retain(|c| (NUDGE..=1.0 - NUDGE).contains(c));
    cuts.sort_by(f32::total_cmp);
    cuts.dedup_by(|next, kept| *next - *kept < NUDGE - f32::EPSILON);
    cuts
}

/// The least and the most the marker `k` of `cuts` can stand at.
fn room(cuts: &[f32], k: usize) -> (f32, f32) {
    let lo = if k == 0 { NUDGE } else { cuts[k - 1] + NUDGE };
    (lo, (cuts.get(k + 1).map_or(1.0, |n| *n) - NUDGE).max(lo))
}

/// Snaps every marker that has the room and lists the moves in order; the others stay where they are.
fn settle(cuts: &mut [f32], mode: u32, peaks: &[f32]) -> Vec<(usize, f32)> {
    let mut moves = Vec::new();
    // A marker that moved can make room for another, and none moves twice.
    while let Some((k, to)) = (0..cuts.len()).find_map(|k| {
        let (to, (lo, hi)) = (snap(cuts[k], mode, peaks), room(cuts, k));
        (to != cuts[k] && (lo..=hi).contains(&to)).then_some((k, to))
    }) {
        cuts[k] = to;
        moves.push((k, to));
    }
    moves
}

/// A marker let go snaps to the grid or to the nearest onset; with the focus on one, Left and Right move it, and 1 to 9 play a slice.
#[component]
pub fn SampleSlicer(props: SampleSlicerProps, cx: Scope<SampleSlicerEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S16.0,
        Size::Default => space::S16.0 + space::S8.0,
        Size::Large => space::S16.0 * 2.0,
    };
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let (cuts, mode, seen) = (signal(Vec::<f32>::new()), signal(0u32), signal(0.0f32));
    effect(move || {
        cuts.set(apart(props.values.get()));
    });
    let edges = move || {
        let mut e = vec![0.0];
        e.extend(cuts.get());
        e.push(1.0);
        e
    };
    // On a touch screen the narrowest slice is as wide as a finger, and what outruns the lane scrolls.
    let wide = computed(move || {
        let narrowest = edges().windows(2).map(|e| e[1] - e[0]).fold(1.0, f32::min);
        seen.get().max(touch_min().0 / narrowest)
    });
    let (sweep, flash, from, span) = (animated_value(0.0), animated_value(0.0), animated_value(0.0), animated_value(0.0));
    let group = signal(false);
    let audition = move |i: usize| {
        let e = edges();
        let Some((&a, &b)) = e.get(i).zip(e.get(i + 1)) else {
            return;
        };
        let (w, ms) = (wide.get_untracked(), (b - a) * clip(props.duration.get_untracked()) * 1000.0);
        from.set(a * w);
        span.set(b - a);
        cx.emit(SampleSlicerEvent::Play(i as u32));
        if reduce_motion() || ms <= 0.0 {
            return;
        }
        sweep.keyframes([Keyframe::new(a * w), Keyframe::new(b * w)], KeyframeTiming::new(ms).easing(motion::LINEAR));
        flash.keyframes([Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(ms.max(motion::SLOW)).easing(motion::OUT));
    };
    let place = move |k: usize, share: f32| {
        let (lo, hi) = cuts.with_untracked(|c| room(c, k));
        let to = share.clamp(lo, hi);
        cuts.update(|c| c[k] = to);
        cx.emit(SampleSlicerEvent::Move(k as u32, to));
        to
    };
    let peaks = canvas(move || bars(Painter::new().fill_color(paint(color::muted_foreground().opacity(opacity::QUIET))), &props.peaks.get(), (0.0, 1.0), wide.get(), tall() - space::S2.0))
        .absolute()
        .inset(space::S0)
        .top(space::S1)
        .pointer_events(PointerEvents::None);
    let slices = move || {
        let (e, w) = (edges(), wide.get());
        view()
            .absolute()
            .inset(space::S0)
            .children((0..e.len() - 1).map(move |i| {
                let (a, b) = (e[i] * w, e[i + 1] * w);
                state_transition(view())
                    .role(AccessibilityRole::Button)
                    .focusable(true)
                    .label(move || fill_or((i + 1).to_string().into(), &word(0), &[("n", &(i + 1).to_string())]))
                    .on_press(move || audition(i))
                    .on_focus(move || group.set(true))
                    .on_blur(move || group.set(false))
                    .absolute()
                    .top(space::S0)
                    .bottom(space::S0)
                    .left(px(a))
                    .w(px((b - a).max(stroke::BORDER.0)))
                    .bg(move || if i % 2 == 1 { color::muted() } else { AdaptiveColor::TRANSPARENT })
                    .focus_visible(|s| s.inset_ring(stroke::LINE).inset_ring_color(color::ring))
                    .child(typeset(text((i + 1).to_string()), text::CAPTION).absolute().left(space::S2).bottom(space::S1).tabular_nums().text_color(color::muted_foreground))
            }))
            .into_element()
    };
    let focus = signal(None::<usize>);
    effect(move || {
        let Some(k) = focus.get() else {
            return;
        };
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        let nudge = move |by: f32| {
            if let Some(at) = cuts.with_untracked(|c| c.get(k).copied()) {
                place(k, at + by);
            }
        };
        on_key_with("right", keys, move |_| nudge(NUDGE));
        on_key_with("left", keys, move |_| nudge(-NUDGE));
    });
    let knob = || view().absolute().top(-THUMB / 2.0).size(THUMB).rounded(radius::FULL).border(stroke::LINE).border_color(color::primary).bg(color::background).shadow(shadow::SM);
    let markers = move || {
        let (c, w, h) = (cuts.get(), wide.get(), px(tall()) + FOOT);
        // A finger drags the head and taps the slices under it; a pointer takes the whole line.
        let grip = if is_desktop() { h } else { THUMB };
        view()
            .absolute()
            .inset(space::S0)
            .pointer_events(PointerEvents::BoxNone)
            .children(c.into_iter().enumerate().map(move |(k, share)| {
                let x = animated_value(share * w);
                state_transition(view())
                    .role(AccessibilityRole::Adjustable)
                    .focusable(true)
                    .label(move || fill_or((k + 1).to_string().into(), &word(1), &[("n", &(k + 1).to_string())]))
                    .accessibility_value(move || Some(nsh_core::AccessibilityValue { min: Some(0.0), max: Some(1.0), now: Some(share), text: Some(format!("{share:.3}").into()), ..Default::default() }))
                    .on_focus(move || {
                        focus.set(Some(k));
                        group.set(true);
                    })
                    .on_blur(move || {
                        focus.set(None);
                        group.set(false);
                    })
                    .absolute()
                    .top(space::S0)
                    .left(-space::S2)
                    .w(space::S4)
                    .h(grip)
                    .items_center()
                    .group()
                    .cursor(Cursor::EwResize)
                    .hit_slop(touch_slop(size(space::S4, grip)))
                    .bind_transform(TransformKind::TranslateX, &x)
                    .pan_values(Some(&x), None)
                    .on_pan_end(move |e: &PanEvent| {
                        let to = snap(e.value_x.expect("a marker's pan binds X") / w.max(1.0), mode.get_untracked(), &props.peaks.get_untracked());
                        animate(&x, place(k, to) * w, motion::FAST, motion::OUT);
                    })
                    .child(view().absolute().top(space::S0).w(stroke::LINE).h(h).pointer_events(PointerEvents::None).bg(color::primary))
                    .child(knob().group_focus_visible(ringed))
            }))
            .into_element()
    };
    let resnap = move |m: u32| {
        let mut c = cuts.get_untracked();
        let moves = settle(&mut c, m, &props.peaks.get_untracked());
        cuts.set(c);
        for (k, to) in moves {
            cx.emit(SampleSlicerEvent::Move(k as u32, to));
        }
    };
    let count = move || fill(&word(2), &[("n", &(cuts.get().len() + 1).to_string())]);
    let flashing = move || {
        view()
            .absolute()
            .top(space::S0)
            .bottom(space::S0)
            .left(space::S0)
            .w(px(wide.get()))
            .origin_left()
            .pointer_events(PointerEvents::None)
            .bg(color::primary)
            .bind_opacity(&flash.mul(opacity::REST))
            .bind_transform(TransformKind::TranslateX, &from)
            .bind_transform(TransformKind::ScaleX, &span)
            .into_element()
    };
    let playhead = view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(stroke::LINE).pointer_events(PointerEvents::None).bg(color::primary).bind_opacity(&flash).bind_transform(TransformKind::TranslateX, &sweep);
    let lane = view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .relative()
        .w(move || px(wide.get()) + stroke::BORDER * 2.0)
        .h(move || touch_height(px(tall()) + FOOT + stroke::BORDER * 2.0))
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(color::card)
        .child(view().absolute().inset(space::S0).overflow_hidden().rounded(radius::LG - stroke::BORDER).child(dynamic(slices)).child(dynamic(flashing)).child(peaks).child(playhead))
        .child(dynamic(markers));
    effect(move || {
        if !group.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        for n in 1..=9usize {
            on_key_with(&n.to_string(), keys, move |_| audition(n - 1));
        }
    });
    let snaps = move || segmented_control().label(props.label).items(props.modes).value(move || mode.get()).size(Size::Small).on_change(move |i: &u32| {
        mode.set(*i);
        resnap(*i);
        cx.emit(SampleSlicerEvent::Mode(*i));
    });
    // The scroller cuts what stands over the lane: the heads of the markers, and on a touch screen the room a finger takes over them.
    let over = px(touch_slop(size(space::S4, THUMB)).top.0.max(THUMB.0 / 2.0));
    let total = named(move || word(2), move || view().h(touch_height(size::CONTROL_SMALL)).justify_center().child(typeset(text(count), text::BODY).tabular_nums().text_color(color::muted_foreground)));
    let choice = move || props.modes.with(|m| m.iter().any(|m| says(m)));
    let headed = move || choice() || says(&word(2));
    frame(view(), move || props.variant.get() == SampleSlicerVariant::Plain)
        .gap(space::S4)
        .child(view().flex_row().items_end().justify_between().gap(space::S2).style_when(move || !headed(), |s| s.hidden()).child(when(choice, snaps)).child(total))
        .child(view().w_full().style_when(headed, move |s| s.mt(-over)).on_layout(move |b: &Bounds<Points>| seen.set((b.size.width - stroke::BORDER * 2.0).0)).child(scroll().horizontal().scrollbar(false).child(view().pt(over).child(lane))))
}
