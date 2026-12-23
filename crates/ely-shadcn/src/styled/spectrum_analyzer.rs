//! 0345 SpectrumAnalyzer: log-spaced bands that dance about the measured spectrum on the render thread, each with a peak-hold line that falls slower than it rose; bars cross-fade to a dot line, freeze holds every band where it is, and a tap reads one band (reference image 9 level bars, image 5 graticule).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        segmented_control::{SegmentedControlVariant, segmented_control},
        text::typeset,
        toggle_button::{ToggleButtonVariant, toggle_button},
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`SpectrumAnalyzer`]; `inverse` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SpectrumAnalyzerVariant {
    /// Signal bars on an ink screen.
    #[default]
    Inverse,
    /// Ink bars on a bone screen.
    Outline,
}

/// The props of [`SpectrumAnalyzer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpectrumAnalyzerProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// Band levels, 0 to 1, low to high, spaced evenly from 20 Hz to 20 kHz on a log scale.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// Frequency legends under the axis, such as `1K`; each sits at its frequency.
    #[prop(default)]
    pub bands: Prop<Vec<SharedString>>,
    /// The display mode names: bars, then line.
    #[prop(default)]
    pub modes: Prop<Vec<SharedString>>,
    /// The unit legend, the freeze key legend, and the readout with `{freq}` and `{db}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SpectrumAnalyzerVariant>,
    /// The screen height: 96, 128 or 192 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`SpectrumAnalyzer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SpectrumAnalyzerEvent {
    /// The display mode changed.
    #[args(index)]
    Mode(u32),
    /// Freeze turned on or off.
    #[args(frozen)]
    Freeze(bool),
}

/// Keyframes per band in one dance loop.
const BEATS: usize = 8;

/// The lowest and highest frequency on the axis, in hertz.
const LOW: f32 = 20.0;
const HIGH: f32 = 20000.0;

/// A repeatable 0..1 jitter for band `i`, beat `k`.
fn jitter(i: usize, k: usize) -> f32 {
    let n = (i as u32).wrapping_mul(2654435761) ^ (k as u32).wrapping_mul(40503);
    (n.wrapping_mul(2246822519) >> 16 & 0xff) as f32 / 255.0
}

/// The center frequency of band `i` of `n`.
fn hertz(i: usize, n: usize) -> f32 {
    LOW * (HIGH / LOW).powf((i as f32 + 0.5) / n as f32)
}

/// Where `hz` sits on the axis, 0 to 1.
fn place(hz: f32) -> f32 {
    ((hz / LOW).ln() / (HIGH / LOW).ln()).clamp(0.0, 1.0)
}

/// A legend like `250` or `4K` read as hertz.
fn legend_hertz(legend: &str) -> Option<f32> {
    let t = legend.trim();
    match t.strip_suffix(['K', 'k']) {
        Some(k) => k.parse::<f32>().ok().map(|v| v * 1000.0),
        None => t.parse::<f32>().ok(),
    }
}

/// A spectrum screen: tap a band or, with focus, step bands with the arrows; F freezes.
#[component]
pub fn SpectrumAnalyzer(props: SpectrumAnalyzerProps, cx: Scope<SpectrumAnalyzerEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S9.0 + space::S6.0,
        Size::Default => space::S9.0 * 2.0,
        Size::Large => space::S9.0 * 3.0,
    };
    let inverse = move || props.variant.get() == SpectrumAnalyzerVariant::Inverse;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let count = move || props.values.with(Vec::len);
    let (mode, frozen, cursor, wide) = (signal(0u32), signal(false), signal(None::<usize>), signal(0.0f32));
    let morph = animated_value(0.0);
    effect(move || animate(&morph, mode.get() as f32, motion::BASE, motion::OUT));
    let bar = move || if inverse() { color::signal() } else { color::foreground() };
    let cap = move || if inverse() { color::inverse_accent() } else { color::accent() };
    let band = move |i: usize| {
        let level = props.values.with(|v| v.get(i).copied().unwrap_or(0.0)).clamp(0.0, 1.0);
        let (value, peak) = (animated_value(level), animated_value(level));
        effect(move || {
            if frozen.get() {
                value.stop();
                peak.stop();
                return;
            }
            if reduce_motion() {
                value.set(level);
                peak.set(level);
                return;
            }
            let beats: Vec<f32> = (0..BEATS).map(|k| level * (0.55 + 0.45 * jitter(i, k))).collect();
            let mut held = vec![0.0f32; BEATS];
            let fall = level * 0.08;
            let mut top = beats.iter().copied().fold(0.0, f32::max);
            for pass in 0..2 {
                for k in 0..BEATS {
                    top = beats[k].max(top - fall);
                    if pass == 1 {
                        held[k] = top;
                    }
                }
            }
            let at = |k: usize| k as f32 / BEATS as f32;
            let period = motion::EMPHASIS * (2 + i % 3) as f32;
            let timing = KeyframeTiming::new(period).easing(motion::LINEAR).infinite();
            value.keyframes((0..=BEATS).map(|k| Keyframe::at(at(k), beats[k % BEATS])), timing.clone());
            peak.keyframes((0..=BEATS).map(|k| Keyframe::at(at(k), held[k % BEATS])), timing);
        });
        let h = tall();
        view()
            .relative()
            .flex_1()
            .h_full()
            .child(view().absolute().left(stroke::HAIRLINE).right(stroke::HAIRLINE).bottom(space::S0).h(px(h)).origin_bottom().bg(bar).bind_opacity(&morph.interpolate(&[0.0, 1.0], &[1.0, 0.0])).bind_transform(TransformKind::ScaleY, &value))
            .child(view().absolute().left(stroke::HAIRLINE).right(stroke::HAIRLINE).top(space::S0).h(space::S1).rounded(radius::PILL).bg(bar).bind_opacity(&morph).bind_transform(TransformKind::TranslateY, &value.interpolate(&[0.0, 1.0], &[h - space::S1.0, 0.0])))
            .child(view().absolute().left(space::S0).right(space::S0).top(space::S0).h(stroke::BORDER).bg(cap).bind_transform(TransformKind::TranslateY, &peak.interpolate(&[0.0, 1.0], &[h - stroke::BORDER.0, 0.0])))
    };
    let bands = move || {
        view().absolute().inset(space::S0).flex_row().children((0..count()).map(band)).into_element()
    };
    let grid = canvas(move || {
        let (w, h) = (wide.get(), tall());
        let line = if inverse() { color::inverse_line() } else { color::border() };
        let mut p = Painter::new().stroke_color(nsh_core::prelude::color(line)).line_width(stroke::HAIRLINE.0).line_dash(&[space::S1, space::S1]).begin_path();
        for k in 1..4 {
            let y = h * k as f32 / 4.0;
            p = p.move_to(0.0, y).line_to(w, y);
        }
        let marks = props.bands.with(|b| b.iter().filter_map(|l| legend_hertz(l)).collect::<Vec<_>>());
        for hz in marks {
            let x = place(hz) * w;
            p = p.move_to(x, 0.0).line_to(x, h);
        }
        p.stroke().line_dash(&[])
    })
    .absolute()
    .inset(space::S0);
    let pick = move |to: Option<usize>| cursor.set(to.map(|i| i.min(count().saturating_sub(1))));
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("right", keys.clone(), move |_| pick(Some(cursor.get_untracked().map_or(0, |i| i + 1))));
        on_key_with("left", keys.clone(), move |_| pick(Some(cursor.get_untracked().map_or(0, |i| i.saturating_sub(1)))));
        on_key_with("f", keys.clone(), move |_| {
            let on = !frozen.get_untracked();
            frozen.set(on);
            cx.emit(SpectrumAnalyzerEvent::Freeze(on));
        });
    });
    let readout = move || {
        let i = cursor.get()?;
        let level = props.values.with(|v| v.get(i).copied())?;
        let hz = hertz(i, count());
        let freq = if hz >= 1000.0 { format!("{:.1}K", hz / 1000.0) } else { format!("{hz:.0}") };
        let db = 20.0 * level.max(0.001).log10();
        Some(SharedString::from(word(2).replace("{freq}", &freq).replace("{db}", &format!("{db:.1}"))))
    };
    let slot = animated_value(0.0);
    effect(move || {
        if let Some(i) = cursor.get() {
            animate(&slot, i as f32 * wide.get() / count().max(1) as f32, motion::FAST, motion::OUT);
        }
    });
    let screen = state_transition(view())
        .role(AccessibilityRole::Adjustable)
        .focusable(true)
        .label(props.label)
        .accessibility_value(move || readout().map(|r| nsh_core::AccessibilityValue { min: None, max: None, now: None, text: Some(r.to_string().into()), ..Default::default() }))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .relative()
        .w_full()
        .h(move || touch_height(px(tall())))
        .overflow_hidden()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if inverse() { color::inverse() } else { color::card() })
        .focus_visible(|s| s.border_color(color::ring))
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .on_press_up(move |e: &PressEvent| pick(Some((e.position.x.0 / wide.get_untracked().max(1.0) * count() as f32) as usize)))
        .child(grid)
        .child(dynamic(bands))
        .child(dynamic(move || {
            cursor.get().map(|_| view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(px(wide.get() / count().max(1) as f32)).border(stroke::HAIRLINE).border_color(cap).bind_transform(TransformKind::TranslateX, &slot))
        }));
    let axis = move || {
        let legends = props.bands.get();
        view()
            .relative()
            .w_full()
            .h(space::S3)
            .child(typeset(text(move || word(0)), text::MICRO).absolute().top(space::S0).right(space::S0).text_color(color::muted_foreground))
            .children(legends.into_iter().filter_map(move |l| {
                let Some(hz) = legend_hertz(&l) else {
                    log::warn!(target: "ely::spectrum", "the band legend {l:?} is not a frequency");
                    return None;
                };
                Some(typeset(text(l), text::MICRO).absolute().whitespace_nowrap().top(space::S0).left(px(place(hz) * wide.get())).text_color(color::muted_foreground))
            }))
            .into_element()
    };
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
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
                            cx.emit(SpectrumAnalyzerEvent::Mode(*i));
                        }),
                )
                .child(dynamic(move || readout().map(|r| typeset(text(r), text::LABEL).text_color(color::foreground))))
                .child(
                    toggle_button()
                        .label(Prop::bind(move || word(1)))
                        .pressed(Prop::bind(move || frozen.get()))
                        .variant(ToggleButtonVariant::Accent)
                        .size(Size::Small)
                        .on_change(move |on: &bool| {
                            frozen.set(*on);
                            cx.emit(SpectrumAnalyzerEvent::Freeze(*on));
                        }),
                ),
        )
        .child(screen)
        .child(dynamic(axis))
}
