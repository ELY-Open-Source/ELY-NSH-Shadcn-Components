//! 0334 PatternGrid: patterns in rows of four, each with its steps in small; a chosen one waits for the end of the bar.

use std::time::Duration;

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    styled::{
        button::{ButtonVariant, face},
        icon::{IconGlyph, icon},
        look::{says, told},
        metronome::tempo,
        text_field::caption,
    },
    tokens::{color, motion, opacity, radius, space, stroke},
};

/// The look of a [`PatternGrid`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PatternGridVariant {
    /// Tiles with a border.
    #[default]
    Outline,
    /// Tiles with a quiet fill.
    Secondary,
}

/// The props of [`PatternGrid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PatternGridProps {
    /// The heading above it.
    pub label: Prop<SharedString>,
    /// The patterns' names, four to a row.
    #[prop(default)]
    pub patterns: Prop<Vec<SharedString>>,
    /// The pattern that plays: its index.
    #[prop(default)]
    pub value: Prop<u32>,
    /// What screen readers add to the pattern that waits, then to the one that plays.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The tempo in beats per minute; a bar is four beats.
    #[prop(default = 120.0)]
    pub tempo: Prop<f32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PatternGridVariant>,
    /// The height of a tile: 56, 64 or 80 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`PatternGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PatternGridEvent {
    /// A pattern was chosen for the next bar.
    #[args(index)]
    Queue(u32),
    /// The chosen pattern started with the bar.
    #[args(index)]
    Change(u32),
}

/// Tiles in a row.
const ROW: usize = 4;

/// Steps in a line of a tile.
const LINE: usize = 8;

/// The sixteen steps drawn for pattern `i`, the same each time.
fn steps(i: usize) -> u16 {
    let seed = (i as u32 + 1).wrapping_mul(0x9E37_79B9);
    (seed ^ (seed >> 13) ^ 0x1111) as u16
}

/// A line runs along the pattern that plays, once a bar; the mark of one that waits blinks on the beat until its turn comes.
#[component]
pub fn PatternGrid(props: PatternGridProps, cx: Scope<PatternGridEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S12 + space::S2,
        Size::Default => space::S16,
        Size::Large => space::S16 + space::S4,
    };
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let name = move |i: usize| props.patterns.with(|p| p.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let (playing, queued) = (signal(props.value.get_untracked()), signal(None::<u32>));
    effect(move || playing.set(props.value.get()));
    let bar_ms = move || 4.0 * 60000.0 / tempo(props.tempo.get());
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
            let next = queued.get_untracked();
            queued.set(None);
            if let Some(next) = next.filter(|&n| !untracked(move || name(n as usize)).is_empty()) {
                playing.set(next);
                restart();
                cx.emit(PatternGridEvent::Change(next));
            }
        });
    });
    effect(move || {
        if queued.get().is_some() && !reduce_motion() {
            blink.keyframes([Keyframe::new(1.0), Keyframe::at(0.5, opacity::LOW), Keyframe::new(1.0)], KeyframeTiming::new(bar_ms() / 4.0).easing(motion::steps(2)).infinite());
        } else {
            blink.stop();
            blink.set(1.0);
        }
    });
    let tile = move |i: usize| {
        let on = move || playing.get() == i as u32;
        let waiting = move || queued.get() == Some(i as u32);
        let bits = steps(i);
        let step = move |s: usize| view().flex_1().h(space::S1).rounded(radius::FULL).bg(if bits & (1 << s) != 0 { color::primary } else { color::input });
        let button = nsh_base::button()
            .accessibility_label(move || {
                let state = if on() { word(1) } else if waiting() { word(0) } else { SharedString::default() };
                Some(SharedString::from(format!("{} {}", name(i), state).trim().to_string()))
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
            .h(move || touch_height(tall()))
            .px(space::S3)
            .py(space::S2)
            .justify_between()
            .overflow_hidden();
        let mark = dynamic(move || {
            if on() {
                Some(icon().glyph(IconGlyph::Play).size(Size::Small).into_element())
            } else if waiting() {
                Some(view().bind_opacity(&blink).child(icon().glyph(IconGlyph::Clock).size(Size::Small)).into_element())
            } else {
                None
            }
        });
        let progress = view().absolute().left(space::S0).right(space::S0).bottom(space::S0).h(stroke::LINE).bg(color::primary).origin_left().bind_transform(TransformKind::ScaleX, &sweep).style_when(move || !on(), |s| s.hidden());
        face(button, move || if props.variant.get() == PatternGridVariant::Outline { ButtonVariant::Outline } else { ButtonVariant::Secondary })
            .rounded(|| radius::LG)
            .style_when(move || on() || waiting(), |s| s.bg(color::accent).border_color(color::primary))
            .child(view().flex_row().items_center().justify_between().child(text(move || name(i)).number_of_lines(1)).child(mark))
            .child(view().gap(space::S1).children([0, LINE].map(|from| view().flex_row().gap(space::S0_5).children((from..from + LINE).map(step)))))
            .child(progress)
    };
    let offered = told(props.patterns);
    let grid = move || {
        let rows: Vec<Vec<usize>> = offered.with(|o| o.chunks(ROW).map(<[usize]>::to_vec).collect());
        view()
            .gap(space::S2)
            .children(rows.into_iter().map(move |row| view().flex_row().gap(space::S2).children(row.into_iter().map(tile))))
            .into_element()
    };
    view().accessible(false).w_full().gap(space::S3).child(caption(text(props.label).number_of_lines(1))).child(dynamic(grid))
}
