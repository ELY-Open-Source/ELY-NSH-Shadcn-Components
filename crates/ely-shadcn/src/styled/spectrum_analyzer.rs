//! 0345 SpectrumAnalyzer: the levels of a sound from low to high as bars or as a line, each under the mark of its last peak; a press reads one.

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        form::frame,
        knob::paint,
        look::{named, raised, ringed},
        segmented_control::segmented_control,
        text::{fill, measure, typeset},
        toggle_button::{ToggleButtonVariant, toggle_button},
    },
    tokens::{color, motion, opacity, radius, size, space, stroke, text},
};

/// The look of a [`SpectrumAnalyzer`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SpectrumAnalyzerVariant {
    /// In a card.
    #[default]
    Default,
    /// No card around it.
    Plain,
}

/// The props of [`SpectrumAnalyzer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpectrumAnalyzerProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// Band levels, 0 to 1, low to high, spaced evenly from 20 Hz to 20 kHz on a log scale.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// The frequencies named under the axis, such as `1k`; each sits at its frequency.
    #[prop(default)]
    pub bands: Prop<Vec<SharedString>>,
    /// The names of the two ways to draw it: bars, then line.
    #[prop(default)]
    pub modes: Prop<Vec<SharedString>>,
    /// The unit, the freeze button's name, and the readout with `{freq}` and `{db}`.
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

/// How far the mark of a peak stands over its bar.
const MARK_GAP: Points = space::S1;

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

/// A name like `250` or `4k` as hertz.
fn legend_hertz(legend: &str) -> Option<f32> {
    let t = legend.trim();
    match t.strip_suffix(['K', 'k']) {
        Some(k) => k.parse::<f32>().ok().map(|v| v * 1000.0),
        None => t.parse::<f32>().ok(),
    }
}

/// The bars move on the render thread until they are frozen; with the focus, Left and Right step through the bands and F freezes.
#[component]
pub fn SpectrumAnalyzer(props: SpectrumAnalyzerProps, cx: Scope<SpectrumAnalyzerEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S16.0 + space::S8.0,
        Size::Default => space::S16.0 * 2.0,
        Size::Large => space::S16.0 * 3.0,
    };
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let count = move || props.values.with(Vec::len);
    let (mode, frozen, cursor, wide) = (signal(0u32), signal(false), signal(None::<usize>), signal(0.0f32));
    let morph = animated_value(0.0);
    effect(move || animate(&morph, mode.get() as f32, motion::BASE, motion::OUT));
    let level = move |i: usize| props.values.with(|v| v.get(i).copied().filter(|v| v.is_finite()).unwrap_or(0.0)).clamp(0.0, 1.0);
    let band = move |i: usize| {
        let level = level(i);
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
        let slot = || view().absolute().top(space::S0).left(stroke::BORDER).right(stroke::BORDER);
        let bar = slot().h(px(h)).rounded_t(radius::CHECK).bg(color::primary).bind_opacity(&morph.interpolate(&[0.0, 1.0], &[1.0, 0.0]));
        let dash = slot().h(space::S1).rounded(radius::FULL).bg(color::primary).bind_opacity(&morph);
        let mark = slot().h(stroke::LINE).rounded(radius::FULL).bg(|| color::muted_foreground().opacity(opacity::VEIL));
        view()
            .flex_1()
            .h_full()
            .child(bar.bind_transform(TransformKind::TranslateY, &value.interpolate(&[0.0, 1.0], &[h, MARK_GAP.0 * 2.0])))
            .child(dash.bind_transform(TransformKind::TranslateY, &value.interpolate(&[0.0, 1.0], &[h - space::S1.0, MARK_GAP.0 * 2.0])))
            .child(mark.bind_transform(TransformKind::TranslateY, &peak.interpolate(&[0.0, 1.0], &[h - MARK_GAP.0, MARK_GAP.0])))
    };
    let bands = move || {
        view().absolute().inset(space::S0).flex_row().children((0..count()).map(band)).into_element()
    };
    let grid = canvas(move || {
        let (w, h) = (wide.get(), tall());
        let marks = props.bands.with(|b| b.iter().filter_map(|l| legend_hertz(l)).collect::<Vec<_>>());
        let p = Painter::new().stroke_color(paint(color::border())).line_width(stroke::BORDER.0).begin_path();
        let p = (1..4).fold(p, |p, k| p.move_to(0.0, h * k as f32 / 4.0).line_to(w, h * k as f32 / 4.0));
        marks.into_iter().fold(p, |p, hz| p.move_to(place(hz) * w, 0.0).line_to(place(hz) * w, h)).stroke()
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
        on_key_with("right", keys, move |_| pick(Some(cursor.get_untracked().map_or(0, |i| i + 1))));
        on_key_with("left", keys, move |_| pick(Some(cursor.get_untracked().map_or(0, |i| i.saturating_sub(1)))));
        on_key_with("f", keys, move |_| {
            let on = !frozen.get_untracked();
            frozen.set(on);
            cx.emit(SpectrumAnalyzerEvent::Freeze(on));
        });
    });
    let readout = move || {
        let i = cursor.get().filter(|i| *i < count())?;
        let hz = hertz(i, count());
        let freq = format!("{hz:.0}");
        let db = 20.0 * level(i).max(0.001).log10();
        Some(fill(&word(2), &[("freq", &freq), ("db", &format!("{db:.1}"))]))
    };
    let tip = |words: SharedString| {
        view()
            .absolute()
            .top(space::S2)
            .right(space::S2)
            .px(space::S2)
            .py(space::S1)
            .rounded(radius::SM)
            .border(stroke::BORDER)
            .border_color(color::border)
            .bg(color::popover)
            .pointer_events(PointerEvents::None)
            .child(typeset(text(words), text::CAPTION).tabular_nums().text_color(color::popover_foreground))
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
        .accessibility_value(move || readout().map(|r| nsh_core::AccessibilityValue { min: None, max: None, now: None, text: Some(r.as_ref().into()), ..Default::default() }))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .relative()
        .w_full()
        .h(move || touch_height(px(tall()) + stroke::BORDER * 2.0))
        .overflow_hidden()
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(raised)
        .focus_visible(ringed)
        .on_layout(move |b: &Bounds<Points>| wide.set((b.size.width - stroke::BORDER * 2.0).0))
        .on_press_up(move |e: &PressEvent| pick(Some((e.position.x.0 / wide.get_untracked().max(1.0) * count() as f32) as usize)))
        .child(grid)
        .child(dynamic(move || {
            cursor.get().map(|_| view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(px(wide.get() / count().max(1) as f32)).bg(|| color::primary().opacity(opacity::REST)).bind_transform(TransformKind::TranslateX, &slot))
        }))
        .child(dynamic(bands))
        .child(dynamic(move || readout().map(tip)));
    let axis = move || {
        let caption = |words: SharedString| typeset(text(words).whitespace_nowrap(), text::CAPTION).absolute().top(space::S0).text_color(color::muted_foreground);
        view()
            .h(text::CAPTION.line_height)
            .child(caption(word(0)).left(space::S0))
            .children(props.bands.get().into_iter().filter_map(move |name| {
                let Some(hz) = legend_hertz(&name) else {
                    log::warn!(target: "ely::spectrum", "the band name {name:?} is not a frequency");
                    return None;
                };
                let long = measure(&name, text::CAPTION);
                Some(caption(name).left(px((place(hz) * wide.get() - long / 2.0).clamp(0.0, (wide.get() - long).max(0.0)))))
            }))
            .into_element()
    };
    let modes = move || segmented_control().label(props.label).items(props.modes).value(move || mode.get()).size(Size::Small).on_change(move |i: &u32| {
        mode.set(*i);
        cx.emit(SpectrumAnalyzerEvent::Mode(*i));
    });
    let freeze = move || toggle_button().label(move || word(1)).pressed(move || frozen.get()).variant(ToggleButtonVariant::Outline).size(Size::Small).on_change(move |on: &bool| {
        frozen.set(*on);
        cx.emit(SpectrumAnalyzerEvent::Freeze(*on));
    });
    frame(view(), move || props.variant.get() == SpectrumAnalyzerVariant::Plain)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .gap(space::S4)
        .child(view().flex_row().items_end().justify_between().gap(space::S2).child(when(move || !props.modes.with(Vec::is_empty), modes)).child(view().h(touch_height(size::CONTROL_SMALL)).justify_center().child(named(move || word(1), freeze))))
        .child(view().gap(space::S2).child(screen).child(dynamic(axis)))
}
