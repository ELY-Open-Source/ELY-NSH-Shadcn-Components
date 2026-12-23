//! 0334 PatternGrid: eight pattern slots, each with a thumbnail of its steps; the playing slot sweeps a bar-long progress line, a queued slot blinks on the beat and takes over at the bar line (reference image 3 key strips, image 2 lamps).

use std::time::Duration;

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`PatternGrid`]; `paper` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PatternGridVariant {
    /// Bone slots with ink thumbnails.
    #[default]
    Paper,
    /// Ink slots with accent thumbnails.
    Ink,
}

/// The props of [`PatternGrid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PatternGridProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The slot names, four to a row.
    #[prop(default)]
    pub patterns: Prop<Vec<SharedString>>,
    /// The playing slot.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The queued and playing legends.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The tempo in beats per minute; a bar is four beats.
    #[prop(default = 120.0)]
    pub tempo: Prop<f32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PatternGridVariant>,
    /// The slot height: 48, 64 or 80 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`PatternGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PatternGridEvent {
    /// A slot was queued for the next bar.
    #[args(index)]
    Queue(u32),
    /// The queued slot started at the bar line.
    #[args(index)]
    Change(u32),
}

/// Slots to a row.
const ROW: usize = 4;

/// The 16 thumbnail steps of slot `i`, a fixed pattern per slot.
fn steps(i: usize) -> u16 {
    let seed = (i as u32 + 1).wrapping_mul(0x9E37_79B9);
    (seed ^ (seed >> 13) ^ 0x1111) as u16
}

/// A pattern grid: a press queues a slot, which starts on the next bar.
#[component]
pub fn PatternGrid(props: PatternGridProps, cx: Scope<PatternGridEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S8.0 + space::S4.0,
        Size::Default => space::S9.0,
        Size::Large => space::S9.0 + space::S4.0,
    };
    let ink = move || props.variant.get() == PatternGridVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let (playing, queued) = (signal(props.value.get_untracked()), signal(None::<u32>));
    effect(move || playing.set(props.value.get()));
    let bar_ms = move || 4.0 * 60000.0 / props.tempo.get().clamp(20.0, 300.0);
    let (sweep, blink) = (animated_value(0.0), animated_value(1.0));
    let restart = move || {
        if reduce_motion() {
            return;
        }
        sweep.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(bar_ms()).easing(motion::LINEAR).infinite());
    };
    effect(move || {
        let ms = bar_ms();
        restart();
        set_interval(Duration::from_millis(ms as u64), move || {
            if let Some(next) = queued.get_untracked() {
                queued.set(None);
                playing.set(next);
                restart();
                cx.emit(PatternGridEvent::Change(next));
            }
        });
    });
    effect(move || {
        if queued.get().is_some() && !reduce_motion() {
            blink.keyframes([Keyframe::new(1.0), Keyframe::at(0.5, 0.2), Keyframe::new(1.0)], KeyframeTiming::new(bar_ms() / 4.0).easing(motion::steps(2)).infinite());
        } else {
            blink.stop();
            blink.set(1.0);
        }
    });
    let slot = move |i: usize| {
        let on = move || playing.get() == i as u32;
        let waiting = move || queued.get() == Some(i as u32);
        let thumb = canvas(move || {
            let (bits, w) = (steps(i), space::S2.0);
            let (hit, rest) = if ink() { (color::inverse_accent(), color::inverse_line()) } else { (color::foreground(), color::border()) };
            let mut p = Painter::new();
            for s in 0..16 {
                let lit = bits & (1 << s) != 0;
                p = p.fill_color(nsh_core::prelude::color(if lit { hit } else { rest })).fill_rect((s % 8) as f32 * w, (s / 8) as f32 * w, w - stroke::HAIRLINE.0, w - stroke::HAIRLINE.0);
            }
            p
        })
        .w(px(8.0 * space::S2.0))
        .h(px(2.0 * space::S2.0));
        state_transition(nsh_base::button())
            .accessibility_label(move || {
                let state = if on() { word(1) } else if waiting() { word(0) } else { SharedString::default() };
                Some(SharedString::from(format!("{} {}", props.patterns.with(|p| p.get(i).cloned().unwrap_or_default()), state).trim().to_string()))
            })
            .selected(on)
            .on_press(move || {
                if !on() {
                    queued.set(Some(i as u32));
                    cx.emit(PatternGridEvent::Queue(i as u32));
                }
            })
            .relative()
            .flex_1()
            .h(move || touch_height(px(tall())))
            .p(space::S2)
            .gap(space::S1)
            .justify_between()
            .overflow_hidden()
            .rounded(radius::MICRO)
            .border(move || if on() { stroke::BORDER } else { stroke::HAIRLINE })
            .border_color(move || if on() { color::accent() } else if ink() { color::inverse_line() } else { color::foreground() })
            .bg(move || if ink() { color::inverse() } else { color::card() })
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(
                view()
                    .flex_row()
                    .justify_between()
                    .items_center()
                    .child(typeset(text(move || props.patterns.with(|p| p.get(i).cloned().unwrap_or_default())), text::LABEL).text_color(move || if ink() { color::inverse_foreground() } else { color::foreground() }))
                    .child(dynamic(move || (on() || waiting()).then(|| view().size(space::S2).rounded(radius::PILL).bg(move || if on() { color::signal() } else { color::accent() }).bind_opacity(&blink.interpolate(&[0.2, 1.0], &[if waiting() { 0.2 } else { 1.0 }, 1.0]))))),
            )
            .child(thumb)
            .child(dynamic(move || {
                if on() {
                    Some(view().absolute().left(space::S0).right(space::S0).bottom(space::S0).h(stroke::BORDER).bg(color::accent).origin_left().bind_transform(TransformKind::ScaleX, &sweep).into_element())
                } else if waiting() {
                    Some(typeset(text(move || word(0)), text::MICRO).absolute().right(space::S2).bottom(space::S1).text_color(color::accent).bind_opacity(&blink).into_element())
                } else {
                    None
                }
            }))
    };
    let grid = move || {
        let n = props.patterns.with(Vec::len);
        view()
            .gap(space::S2)
            .children((0..n.div_ceil(ROW)).map(move |r| view().flex_row().gap(space::S2).children((r * ROW..((r + 1) * ROW).min(n)).map(slot))))
            .into_element()
    };
    view().accessible(false).w_full().gap(space::S2).child(typeset(text(props.label), text::MICRO).text_color(color::muted_foreground)).child(dynamic(grid))
}
