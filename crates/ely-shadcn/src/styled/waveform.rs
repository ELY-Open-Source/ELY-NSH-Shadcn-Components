//! 0343 Waveform: a clip's peaks mirrored about the center line; the playhead runs on the render thread and paints the played part, a drag selects a region that follows the finger natively, and the zoom keys punch the view in (reference image 5 graticule, image 9 level bars).

use std::time::Duration;

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        scrubber::clock,
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`Waveform`]; `paper` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum WaveformVariant {
    /// Ink peaks on bone; the played part in accent.
    #[default]
    Paper,
    /// Bone peaks on ink; the played part in signal.
    Ink,
}

/// The props of [`Waveform`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WaveformProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The clip's peaks, 0 to 1, evenly over its length.
    #[prop(default)]
    pub peaks: Prop<Vec<f32>>,
    /// The playhead in seconds.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The clip's length in seconds.
    #[prop(default)]
    pub duration: Prop<f32>,
    /// Whether the playhead runs.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// The playhead name with `{time}`, the region readout with `{start}` and `{end}`, and the zoom in and out key names.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<WaveformVariant>,
    /// The lane height: 48, 64 or 96 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`Waveform`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WaveformEvent {
    /// The playhead moved, in seconds.
    #[args(seconds)]
    Seek(f32),
    /// A region was selected, in seconds.
    #[args(start, end)]
    Select(f32, f32),
    /// The zoom changed: 1, 2, 4 or 8.
    #[args(zoom)]
    Zoom(u32),
}

/// The deepest zoom as a power of two.
const DEEPEST: u32 = 3;

/// Mirrored peak bars of `peaks` over `(from, span)` of the clip, each a 4 pt column of a `w` by `h` lane.
pub(crate) fn bars(mut p: Painter, peaks: &[f32], (from, span): (f32, f32), w: f32, h: f32) -> Painter {
    if peaks.is_empty() || w <= 0.0 {
        return p;
    }
    let pitch = space::S1.0;
    let count = (w / pitch).floor() as usize;
    for b in 0..count {
        let (f0, f1) = (from + b as f32 / count as f32 * span, from + (b + 1) as f32 / count as f32 * span);
        let i0 = ((f0 * peaks.len() as f32) as usize).min(peaks.len() - 1);
        let i1 = ((f1 * peaks.len() as f32).ceil() as usize).clamp(i0 + 1, peaks.len());
        let peak = peaks[i0..i1].iter().copied().fold(0.0f32, f32::max).clamp(0.0, 1.0);
        let half = (peak * (h / 2.0 - space::S1.0)).max(stroke::HAIRLINE.0 / 2.0);
        p = p.fill_rect(b as f32 * pitch, h / 2.0 - half, pitch - stroke::HAIRLINE.0, half * 2.0);
    }
    p
}

/// A clip lane: tap to seek, drag to select, zoom with the keys; with focus the arrows step a second and + and - zoom.
#[component]
pub fn Waveform(props: WaveformProps, cx: Scope<WaveformEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S8.0,
        Size::Default => space::S9.0,
        Size::Large => space::S9.0 + space::S6.0,
    };
    let ink = move || props.variant.get() == WaveformVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let length = move || props.duration.get().max(0.0);
    let (at, zoom, wide) = (signal(0.0f32), signal(0u32), signal(0.0f32));
    let (since, region, dragging) = (signal(None::<nsh_core::time::Instant>), signal(None::<(f32, f32)>), signal(false));
    effect(move || at.set(props.value.get().clamp(0.0, length())));
    let scale = move || (1u32 << zoom.get()) as f32;
    let lo = move || {
        let (d, z) = (length().max(f32::EPSILON), scale());
        (at.get() / d - 0.5 / z).clamp(0.0, 1.0 - 1.0 / z)
    };
    let x_of = move |seconds: f32| (seconds / length().max(f32::EPSILON) - lo()) * scale() * wide.get();
    let sec_of = move |x: f32| ((lo() + x / wide.get_untracked().max(1.0) / scale()) * length()).clamp(0.0, length());
    let running = move || since.get_untracked().map_or(at.get_untracked(), |t0| (at.get_untracked() + (nsh_core::time::now() - t0).as_secs_f32()).min(length()));
    let (head, shown) = (animated_value(0.0), signal(0.0f32));
    effect(move || {
        let (from, w, d) = (at.get(), wide.get(), length());
        let page_end = (lo() + 1.0 / scale()) * d;
        shown.set(from);
        if !props.playing.get() || d <= 0.0 || from >= d {
            if since.get_untracked().is_some() {
                since.set(None);
            }
            head.stop();
            animate(&head, x_of(from), motion::FAST, motion::OUT);
            return;
        }
        since.set(Some(nsh_core::time::now()));
        let left = (page_end - from).max(0.0);
        head.set(x_of(from));
        if !reduce_motion() {
            head.keyframes([Keyframe::new(x_of(from)), Keyframe::new(w)], KeyframeTiming::new(left * 1000.0).easing(motion::LINEAR));
        }
        let flip = set_timeout(Duration::from_secs_f32(left), move || {
            since.set(None);
            at.set(page_end.min(length()));
        });
        let tick = set_interval(Duration::from_millis(motion::TICK as u64), move || shown.set(running()));
        cleanup(move || {
            flip.cancel();
            tick.cancel();
        });
    });
    let seek = move |seconds: f32| {
        let to = seconds.clamp(0.0, length());
        at.set(to);
        cx.emit(WaveformEvent::Seek(to));
    };
    let rezoom = move |by: i32| {
        let to = (zoom.get_untracked() as i32 + by).clamp(0, DEEPEST as i32) as u32;
        if to == zoom.get_untracked() {
            return;
        }
        if since.get_untracked().is_some() {
            at.set(running());
        }
        zoom.set(to);
        cx.emit(WaveformEvent::Zoom(1 << to));
    };
    let punch = animated_value(1.0);
    effect(move || {
        let z = zoom.get();
        punch.set(if z > 0 { 0.5 } else { 2.0 });
        animate(&punch, 1.0, motion::BASE, motion::OUT);
    });
    let (anchor, reach) = (animated_value(0.0), animated_value(0.0));
    effect(move || {
        let Some((s, e)) = region.get() else {
            anchor.set(0.0);
            reach.set(0.0);
            return;
        };
        let _ = (zoom.get(), wide.get());
        let (a, b) = (x_of(s * length()), x_of(e * length()));
        animate(&anchor, a, motion::FAST, motion::OUT);
        animate(&reach, b - a, motion::FAST, motion::OUT);
    });
    let pressed_at = signal(0.0f32);
    let paint = move |played: bool| {
        canvas(move || {
            let (w, h, z, from) = (wide.get(), tall(), scale(), lo());
            let peaks = props.peaks.get();
            let tone = match (played, ink()) {
                (true, false) => color::accent(),
                (true, true) => color::signal(),
                (false, false) => color::foreground(),
                (false, true) => color::inverse_foreground(),
            };
            bars(Painter::new().fill_color(nsh_core::prelude::color(tone)), &peaks, (from, 1.0 / z), w, h)
        })
        .absolute()
        .top(space::S0)
        .left(space::S0)
        .w(move || px(wide.get()))
        .h(move || px(tall()))
    };
    let played = move || {
        let w = wide.get();
        view()
            .absolute()
            .top(space::S0)
            .left(space::S0)
            .w(px(w))
            .h(px(tall()))
            .overflow_hidden()
            .bind_transform(TransformKind::TranslateX, &head.sub(w))
            .child(view().absolute().inset(space::S0).bind_transform(TransformKind::TranslateX, &head.mul(-1.0).add(w)).child(paint(true)))
            .into_element()
    };
    let lit = move || if ink() { color::signal() } else { color::accent() };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("right", keys.clone(), move |_| seek(running() + 1.0));
        on_key_with("left", keys.clone(), move |_| seek(running() - 1.0));
        on_key_with("=", keys.clone(), move |_| rezoom(1));
        on_key_with("-", keys.clone(), move |_| rezoom(-1));
    });
    let lane = state_transition(view())
        .role(AccessibilityRole::Adjustable)
        .focusable(true)
        .label(props.label)
        .accessibility_value(move || Some(nsh_core::AccessibilityValue { min: Some(0.0), max: Some(length()), now: Some(shown.get()), text: Some(word(0).replace("{time}", &clock(shown.get() as f64)).into()), ..Default::default() }))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .relative()
        .w_full()
        .h(move || touch_height(px(tall())))
        .overflow_hidden()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if ink() { color::inverse() } else { color::card() })
        .focus_visible(|s| s.border_color(color::ring))
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .on_press_down(move |e: &PressEvent| {
            pressed_at.set(e.position.x.0);
            anchor.set(e.position.x.0);
            reach.set(0.0);
        })
        .on_press_up(move |_: &PressEvent| {
            if dragging.get_untracked() {
                return;
            }
            region.set(None);
            seek(sec_of(pressed_at.get_untracked()));
        })
        .pan_values(Some(&reach), None)
        .on_pan_start(move |_: &PanEvent| dragging.set(true))
        .on_pan_end(move |e: &PanEvent| {
            dragging.set(false);
            let (a, b) = (pressed_at.get_untracked(), pressed_at.get_untracked() + e.value_x.expect("a waveform's pan binds X"));
            let (s, en) = (sec_of(a.min(b)), sec_of(a.max(b)));
            let d = length().max(f32::EPSILON);
            region.set(Some((s / d, en / d)));
            cx.emit(WaveformEvent::Select(s, en));
        })
        .child(
            view()
                .absolute()
                .inset(space::S0)
                .origin_center()
                .bind_transform(TransformKind::ScaleX, &punch)
                .child(paint(false))
                .child(dynamic(played)),
        )
        .child(dynamic(move || {
            let w = wide.get().max(1.0);
            view().absolute().top(space::S0).left(space::S0).h_full().w(px(w)).origin_left().bg(color::hatch).bind_transform(TransformKind::TranslateX, &anchor).bind_transform(TransformKind::ScaleX, &reach.div(w)).into_element()
        }))
        .child(view().absolute().top(space::S0).h_full().w(stroke::BORDER).bg(lit).bind_transform(TransformKind::TranslateX, &head))
        .child(view().absolute().left(space::S0).right(space::S0).top(move || px(tall() / 2.0)).h(stroke::HAIRLINE).bg(move || if ink() { color::inverse_line() } else { color::border() }));
    let readout = move || region.get().map(|(s, e)| SharedString::from(word(1).replace("{start}", &clock((s * length()) as f64)).replace("{end}", &clock((e * length()) as f64))));
    let quiet = move |glyph: IconGlyph, name: usize, by: i32| icon_button().glyph(glyph).label(Prop::bind(move || word(name))).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || rezoom(by));
    view()
        .w_full()
        .gap(space::S2)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(typeset(text(move || clock(shown.get() as f64)), text::LABEL).text_color(color::foreground))
                .child(view().flex_1().child(dynamic(move || readout().map(|r| typeset(text(r), text::LABEL).text_color(lit)))))
                .child(quiet(IconGlyph::Minus, 3, -1))
                .child(quiet(IconGlyph::Plus, 2, 1)),
        )
        .child(lane)
}
