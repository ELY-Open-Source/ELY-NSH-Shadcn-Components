//! 0349 EqCurve: four bands, each with its handle and its own color, under the line of their sum.

use nsh_core::{TransformKind, canvas::LineJoin, keymap::When, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        chart_legend::series_color,
        envelope_editor::handle,
        form::frame,
        knob::paint,
        look::{named, raised},
        scrubber::THUMB,
        text::{fill, fill_or, typeset},
        toggle_button::{ToggleButtonVariant, toggle_button},
    },
    tokens::{color, motion, opacity, radius, space, stroke, text},
};

/// The look of an [`EqCurve`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum EqCurveVariant {
    /// In a card.
    #[default]
    Default,
    /// No card around it.
    Plain,
}

/// The props of [`EqCurve`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EqCurveProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The four band names, low shelf to high shelf.
    #[prop(default)]
    pub bands: Prop<Vec<SharedString>>,
    /// Per band, its frequency as a share of the log axis from 20 Hz to 20 kHz and its gain from -1 to 1 (±18 dB).
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// The readout with `{band}`, `{freq}` and `{gain}`, the bypass button's name, and the name of a handle with `{band}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<EqCurveVariant>,
    /// The screen height: 96, 128 or 192 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What an [`EqCurve`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EqCurveEvent {
    /// A band moved: its index, frequency in hertz and gain in decibels.
    #[args(band, hertz, db)]
    Change(u32, f32, f32),
    /// Bypass turned on or off.
    #[args(on)]
    Bypass(bool),
}

/// Bands on the curve.
const BANDS: usize = 4;
/// The axis ends in hertz and the gain range in decibels.
const LOW: f32 = 20.0;
const HIGH: f32 = 20000.0;
const RANGE: f32 = 18.0;
/// How steep a band is per axis share.
const SLOPE: f32 = 9.0;
/// One arrow-key step of a frequency share and of a gain.
const NUDGE: f32 = 1.0 / 64.0;
const GAIN_STEP: f32 = 1.0 / RANGE;

/// Band `band`'s shape at full gain, from 0 to 1, at axis distance `d` from its center.
fn shape(band: usize, d: f32) -> f32 {
    match band {
        0 => 1.0 / (1.0 + (d * SLOPE).exp()),
        b if b == BANDS - 1 => 1.0 / (1.0 + (-d * SLOPE).exp()),
        _ => (-(d * SLOPE / 2.0).powi(2)).exp(),
    }
}

/// A band follows its handle and the sum catches up as it is let go; with the focus on one, the arrows move it and B bypasses.
#[component]
pub fn EqCurve(props: EqCurveProps, cx: Scope<EqCurveEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S16.0 + space::S8.0,
        Size::Default => space::S16.0 * 2.0,
        Size::Large => space::S16.0 * 3.0,
    };
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let name = move |i: usize| props.bands.with(|b| b.get(i).cloned().unwrap_or_default());
    let (bands, wide, chosen, bypass) = (signal([(0.15f32, 0.0f32), (0.4, 0.0), (0.65, 0.0), (0.9, 0.0)]), signal(0.0f32), signal(0usize), signal(false));
    effect(move || {
        let v = props.values.get();
        let mut b = [(0.15f32, 0.0f32), (0.4, 0.0), (0.65, 0.0), (0.9, 0.0)];
        for (i, band) in b.iter_mut().enumerate() {
            if let (Some(f), Some(g)) = (v.get(i * 2), v.get(i * 2 + 1)) && f.is_finite() && g.is_finite() {
                *band = (f.clamp(0.0, 1.0), g.clamp(-1.0, 1.0));
            }
        }
        bands.set(b);
    });
    let (live, sum_alpha) = (animated_value(1.0), animated_value(1.0));
    effect(move || animate(&live, if bypass.get() { 0.0 } else { 1.0 }, motion::SLOW, motion::OUT));
    let nodes: [(AnimatedValue, AnimatedValue); BANDS] = std::array::from_fn(|_| (animated_value(0.0), animated_value(0.0)));
    effect(move || {
        let (b, w, h) = (bands.get(), wide.get(), tall());
        for (i, (x, y)) in nodes.iter().enumerate() {
            animate(x, b[i].0 * w, motion::FAST, motion::OUT);
            animate(y, (1.0 - b[i].1) * h / 2.0, motion::FAST, motion::OUT);
        }
    });
    let hertz = |share: f32| LOW * (HIGH / LOW).powf(share);
    let commit = move |i: usize, share: f32, gain: f32| {
        let mut b = bands.get_untracked();
        b[i] = (share.clamp(0.0, 1.0), gain.clamp(-1.0, 1.0));
        bands.set(b);
        chosen.set(i);
        animate(&sum_alpha, 1.0, motion::BASE, motion::OUT);
        cx.emit(EqCurveEvent::Change(i as u32, hertz(b[i].0), b[i].1 * RANGE));
    };
    let flip = move || {
        let on = !bypass.get_untracked();
        bypass.set(on);
        cx.emit(EqCurveEvent::Bypass(on));
    };
    let grid = canvas(move || {
        let (w, h) = (wide.get(), tall());
        let p = Painter::new().stroke_color(paint(color::border())).line_width(stroke::BORDER.0).begin_path();
        let p = [100.0f32, 1000.0, 10000.0].into_iter().map(|hz| (hz / LOW).ln() / (HIGH / LOW).ln() * w).fold(p, |p, x| p.move_to(x, 0.0).line_to(x, h));
        (1..4).fold(p, |p, k| p.move_to(0.0, h * k as f32 / 4.0).line_to(w, h * k as f32 / 4.0)).stroke()
    })
    .absolute()
    .inset(space::S0);
    let lobe = move |i: usize| {
        let (w, h) = (wide.get(), tall());
        let (x, y) = nodes[i];
        canvas(move || {
            let steps = w.max(2.0) as usize * 2;
            let p = Painter::new().fill_color(paint(series_color(i).opacity(opacity::REST))).begin_path().move_to(0.0, h / 2.0);
            let p = (0..=steps).map(|s| s as f32 / steps as f32 * w * 2.0).fold(p, |p, x| p.line_to(x, h / 2.0 - shape(i, (x - w) / w) * h / 2.0));
            p.line_to(w * 2.0, h / 2.0).close_path().fill()
        })
        .absolute()
        .top(space::S0)
        .left(px(-w))
        .w(px(w * 2.0))
        .h(px(h))
        .origin_center()
        .bind_transform(TransformKind::TranslateX, &x)
        .bind_transform(TransformKind::ScaleY, &y.interpolate(&[0.0, h], &[1.0, -1.0]))
    };
    let sum = canvas(move || {
        let (b, w, h) = (bands.get(), wide.get(), tall());
        let steps = w.max(2.0) as usize;
        let at = |s: usize| {
            let x = s as f32 / steps as f32;
            let g: f32 = (0..BANDS).map(|i| b[i].1 * shape(i, x - b[i].0)).sum::<f32>().clamp(-1.0, 1.0);
            (x * w, h / 2.0 - g * h / 2.0)
        };
        let p = Painter::new().stroke_color(paint(color::primary())).line_width(stroke::LINE.0).line_join(LineJoin::Round).begin_path().move_to(0.0, at(0).1);
        (1..=steps).fold(p, |p, s| p.line_to(at(s).0, at(s).1)).stroke()
    })
    .absolute()
    .inset(space::S0)
    .bind_opacity(&sum_alpha);
    let focus = signal(None::<usize>);
    effect(move || {
        let Some(i) = focus.get() else {
            return;
        };
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        let now = move || bands.get_untracked()[i];
        on_key_with("right", keys, move |_| commit(i, now().0 + NUDGE, now().1));
        on_key_with("left", keys, move |_| commit(i, now().0 - NUDGE, now().1));
        on_key_with("up", keys, move |_| commit(i, now().0, now().1 + GAIN_STEP));
        on_key_with("down", keys, move |_| commit(i, now().0, now().1 - GAIN_STEP));
        on_key_with("b", keys, move |_| flip());
    });
    let readout = move || {
        let i = chosen.get();
        let (share, gain) = bands.get()[i];
        let hz = hertz(share);
        let freq = format!("{hz:.0}");
        fill(&word(0), &[("band", &name(i)), ("freq", &freq), ("gain", &format!("{:+.1}", gain * RANGE))])
    };
    let node = move |i: usize| {
        let (x, y) = nodes[i];
        handle(move || series_color(i))
            .role(AccessibilityRole::Adjustable)
            .focusable(true)
            .label(move || fill_or(name(i), &word(2), &[("band", &name(i))]))
            .accessibility_value(move || Some(nsh_core::AccessibilityValue { min: Some(-RANGE), max: Some(RANGE), now: Some(bands.get()[i].1 * RANGE), text: Some(readout().as_ref().into()), ..Default::default() }))
            .on_focus(move || {
                focus.set(Some(i));
                chosen.set(i);
            })
            .on_blur(move || focus.set(None))
            .left(stroke::BORDER - THUMB / 2.0)
            .top(stroke::BORDER - THUMB / 2.0)
            .bg(move || if chosen.get() == i { series_color(i) } else { color::background() })
            .bind_transform(TransformKind::TranslateX, &x)
            .bind_transform(TransformKind::TranslateY, &y)
            .pan_values(Some(&x), Some(&y))
            .on_pan_start(move |_: &PanEvent| {
                chosen.set(i);
                animate(&sum_alpha, opacity::LOW, motion::FAST, motion::OUT);
            })
            .on_pan_end(move |e: &PanEvent| {
                let (nx, ny) = (e.value_x.expect("an EQ node's pan binds X"), e.value_y.expect("an EQ node's pan binds Y"));
                commit(i, nx / wide.get_untracked().max(1.0), 1.0 - ny / (tall() / 2.0));
            })
    };
    let lobes = dynamic(move || view().absolute().inset(space::S0).children((0..BANDS).map(lobe)).into_element());
    let plot = view()
        .relative()
        .h(move || px(tall()) + stroke::BORDER * 2.0)
        .overflow_hidden()
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(raised)
        .on_layout(move |b: &Bounds<Points>| wide.set((b.size.width - stroke::BORDER * 2.0).0))
        .child(grid)
        .child(view().absolute().inset(space::S0).origin_center().bind_transform(TransformKind::ScaleY, &live).child(lobes).child(sum));
    let mark = view().size(space::S2).rounded(radius::FULL).bg(move || series_color(chosen.get()));
    let figures = view().flex_row().items_center().gap(space::S2).child(mark).child(typeset(text(readout), text::LABEL).tabular_nums().text_color(color::foreground));
    let off = move || toggle_button().label(move || word(1)).pressed(move || bypass.get()).variant(ToggleButtonVariant::Outline).size(Size::Small).on_change(move |_: &bool| flip());
    frame(view(), move || props.variant.get() == EqCurveVariant::Plain)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .gap(space::S4)
        .child(view().flex_row().flex_wrap().items_center().justify_between().gap(space::S2).child(figures).child(named(move || word(1), off)))
        .child(view().relative().child(plot).children((0..BANDS).map(move |i| named(move || name(i), move || node(i)))))
}
