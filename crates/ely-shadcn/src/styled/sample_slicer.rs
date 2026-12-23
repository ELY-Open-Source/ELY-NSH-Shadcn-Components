//! 0351 SampleSlicer: a sample cut at markers into alternately shaded slices; a tap auditions a slice, which flashes while a playhead sweeps it at its real length on the render thread, and markers follow the finger natively, snapping to the grid or to the nearest transient (reference image 5 graticule, image 1 hatch).

use nsh_core::{PointerEvents, TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::{animate, state_transition},
    styled::{
        segmented_control::{SegmentedControlVariant, segmented_control},
        text::typeset,
        waveform::bars,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`SampleSlicer`]; `paper` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SampleSlicerVariant {
    /// Ink peaks on bone, accent markers.
    #[default]
    Paper,
    /// Bone peaks on ink, signal markers.
    Ink,
}

/// The props of [`SampleSlicer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SampleSlicerProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The sample's peaks, 0 to 1, evenly over its length.
    #[prop(default)]
    pub peaks: Prop<Vec<f32>>,
    /// The cut markers as shares of the sample, 0 to 1.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// The sample's length in seconds.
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
    /// The lane height: 64, 96 or 128 pt.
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

/// `share` moved to the nearest grid line (mode 0) or the nearest transient in `peaks` (mode 1).
fn snap(share: f32, mode: u32, peaks: &[f32]) -> f32 {
    if mode == 0 || peaks.len() < 2 {
        return (share * GRID).round() / GRID;
    }
    let onsets = (1..peaks.len()).filter(|&i| peaks[i] - peaks[i - 1] >= ONSET).map(|i| i as f32 / peaks.len() as f32);
    onsets.min_by(|a, b| (a - share).abs().total_cmp(&(b - share).abs())).unwrap_or(share)
}

/// A slicer: tap a slice or press its number to hear it; drag a marker, or focus it and use the arrows.
#[component]
pub fn SampleSlicer(props: SampleSlicerProps, cx: Scope<SampleSlicerEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S9.0,
        Size::Default => space::S9.0 + space::S6.0,
        Size::Large => space::S9.0 * 2.0,
    };
    let ink = move || props.variant.get() == SampleSlicerVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let (cuts, mode, wide) = (signal(Vec::<f32>::new()), signal(0u32), signal(0.0f32));
    effect(move || {
        let mut v: Vec<f32> = props.values.get().into_iter().map(|c| c.clamp(0.0, 1.0)).collect();
        v.sort_by(f32::total_cmp);
        v.dedup();
        cuts.set(v);
    });
    let edges = move || {
        let mut e = vec![0.0];
        e.extend(cuts.get());
        e.push(1.0);
        e
    };
    let lit = move || if ink() { color::signal() } else { color::accent() };
    let (sweep, flash, from, span) = (animated_value(0.0), animated_value(0.0), animated_value(0.0), animated_value(0.0));
    let group = signal(false);
    let audition = move |i: usize| {
        let e = edges();
        let Some((&a, &b)) = e.get(i).zip(e.get(i + 1)) else {
            return;
        };
        let (w, ms) = (wide.get_untracked(), (b - a) * props.duration.get_untracked().max(0.0) * 1000.0);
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
        let mut c = cuts.get_untracked();
        let lo = if k == 0 { 0.0 } else { c[k - 1] + NUDGE };
        let hi = c.get(k + 1).map_or(1.0, |n| n - NUDGE);
        let to = share.clamp(lo, hi.max(lo));
        c[k] = to;
        cuts.set(c);
        cx.emit(SampleSlicerEvent::Move(k as u32, to));
    };
    let lane_paint = canvas(move || {
        let (w, h) = (wide.get(), tall());
        let peaks = props.peaks.get();
        let tone = if ink() { color::inverse_foreground() } else { color::foreground() };
        bars(Painter::new().fill_color(nsh_core::prelude::color(tone)), &peaks, (0.0, 1.0), w, h)
    })
    .absolute()
    .inset(space::S0)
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
                    .label(move || SharedString::from(word(0).replace("{n}", &(i + 1).to_string())))
                    .on_press(move || audition(i))
                    .on_focus(move || group.set(true))
                    .on_blur(move || group.set(false))
                    .absolute()
                    .top(space::S0)
                    .bottom(space::S0)
                    .left(px(a))
                    .w(px((b - a).max(stroke::HAIRLINE.0)))
                    .bg(move || if i % 2 == 1 { color::hatch() } else { AdaptiveColor::TRANSPARENT })
                    .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
                    .child(typeset(text((i + 1).to_string()), text::MICRO).absolute().left(space::S1).bottom(space::S1).text_color(move || if ink() { color::inverse_foreground() } else { color::muted_foreground() }))
            }))
            .into_element()
    };
    let focus = signal(None::<usize>);
    effect(move || {
        let Some(k) = focus.get() else {
            return;
        };
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("right", keys.clone(), move |_| place(k, cuts.get_untracked()[k] + NUDGE));
        on_key_with("left", keys.clone(), move |_| place(k, cuts.get_untracked()[k] - NUDGE));
    });
    let markers = move || {
        let (c, w, h) = (cuts.get(), wide.get(), tall());
        view()
            .absolute()
            .inset(space::S0)
            .pointer_events(PointerEvents::BoxNone)
            .children(c.into_iter().enumerate().map(move |(k, share)| {
                let x = animated_value(share * w);
                state_transition(view())
                    .role(AccessibilityRole::Adjustable)
                    .focusable(true)
                    .label(move || SharedString::from(word(1).replace("{n}", &(k + 1).to_string())))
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
                    .left(px(-space::S2.0))
                    .w(space::S4)
                    .h(px(h))
                    .items_center()
                    .hit_slop(touch_slop(nsh_core::Size::new(space::S4, px(h))))
                    .bind_transform(TransformKind::TranslateX, &x)
                    .pan_values(Some(&x), None)
                    .on_pan_end(move |e: &PanEvent| {
                        let to = snap(e.value_x.expect("a marker's pan binds X") / w.max(1.0), mode.get_untracked(), &props.peaks.get_untracked());
                        animate(&x, to * w, motion::FAST, motion::OUT);
                        place(k, to);
                    })
                    .focus_visible(|s| s.bg(color::accent))
                    .child(view().w(space::S3).h(space::S3).rounded(radius::KEY).bg(lit))
                    .child(view().w(stroke::BORDER).flex_1().bg(lit))
            }))
            .into_element()
    };
    let resnap = move |m: u32| {
        let peaks = props.peaks.get_untracked();
        let mut c: Vec<f32> = cuts.get_untracked().into_iter().map(|s| snap(s, m, &peaks)).collect();
        c.dedup();
        cuts.set(c);
    };
    let count = move || SharedString::from(word(2).replace("{n}", &(cuts.get().len() + 1).to_string()));
    let lane = view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .relative()
        .w_full()
        .h(move || touch_height(px(tall())))
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if ink() { color::inverse() } else { color::card() })
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(dynamic(slices))
        .child(dynamic(move || {
            let w = wide.get();
            view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(px(w)).origin_left().pointer_events(PointerEvents::None).bg(lit).bind_opacity(&flash.mul(0.35)).bind_transform(TransformKind::TranslateX, &from).bind_transform(TransformKind::ScaleX, &span).into_element()
        }))
        .child(lane_paint)
        .child(view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(stroke::BORDER).pointer_events(PointerEvents::None).bg(lit).bind_opacity(&flash).bind_transform(TransformKind::TranslateX, &sweep))
        .child(dynamic(markers));
    effect(move || {
        if !group.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        for n in 1..=9usize {
            on_key_with(&n.to_string(), keys.clone(), move |_| audition(n - 1));
        }
    });
    view()
        .w_full()
        .gap(space::S2)
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(space::S2)
                .child(
                    segmented_control()
                        .label(props.label)
                        .items(props.modes)
                        .value(Prop::bind(move || mode.get()))
                        .variant(SegmentedControlVariant::Solid)
                        .size(Size::Small)
                        .on_change(move |i: &u32| {
                            mode.set(*i);
                            resnap(*i);
                            cx.emit(SampleSlicerEvent::Mode(*i));
                        }),
                )
                .child(typeset(text(count), text::LABEL).text_color(color::foreground)),
        )
        .child(lane)
}
