//! 0349 EqCurve: four band nodes over their summed response; each band's own shape rides its node natively, since a gain is a vertical scale in decibels and a frequency is a shift on a log axis, the sum dims while a node moves and redraws on release, and bypass flattens everything to the 0 dB line (reference image 5 graticule, image 9 chart tints).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    motion::{animate, state_transition},
    styled::{
        text::typeset,
        toggle_button::{ToggleButtonVariant, toggle_button},
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of an [`EqCurve`]; `inverse` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum EqCurveVariant {
    /// Ink screen, bone sum.
    #[default]
    Inverse,
    /// Bone screen, ink sum.
    Outline,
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
    /// The readout with `{band}`, `{freq}` and `{gain}`, the bypass legend, and the node name with `{band}`.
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

/// The chart tint of band `i`.
fn tint(i: usize) -> AdaptiveColor {
    match i {
        0 => color::chart_1(),
        1 => color::chart_2(),
        2 => color::chart_3(),
        _ => color::chart_4(),
    }
}

/// A four-band EQ: drag a node, or focus it and use the arrows; B bypasses.
#[component]
pub fn EqCurve(props: EqCurveProps, cx: Scope<EqCurveEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S9.0 + space::S6.0,
        Size::Default => space::S9.0 * 2.0,
        Size::Large => space::S9.0 * 3.0,
    };
    let inverse = move || props.variant.get() == EqCurveVariant::Inverse;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let name = move |i: usize| props.bands.with(|b| b.get(i).cloned().unwrap_or_default());
    let (bands, wide, chosen, bypass) = (signal([(0.15f32, 0.0f32), (0.4, 0.0), (0.65, 0.0), (0.9, 0.0)]), signal(0.0f32), signal(0usize), signal(false));
    effect(move || {
        let v = props.values.get();
        let mut b = [(0.15f32, 0.0f32), (0.4, 0.0), (0.65, 0.0), (0.9, 0.0)];
        for (i, band) in b.iter_mut().enumerate() {
            if let (Some(f), Some(g)) = (v.get(i * 2), v.get(i * 2 + 1)) {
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
        let tone = if inverse() { color::inverse_line() } else { color::border() };
        let mut p = Painter::new().stroke_color(nsh_core::prelude::color(tone)).line_width(stroke::HAIRLINE.0).begin_path().move_to(0.0, h / 2.0).line_to(w, h / 2.0);
        for decade in [100.0f32, 1000.0, 10000.0] {
            let x = (decade / LOW).ln() / (HIGH / LOW).ln() * w;
            p = p.move_to(x, 0.0).line_to(x, h);
        }
        p = p.stroke().line_dash(&[space::S1, space::S1]).begin_path();
        for k in [1.0, 3.0] {
            p = p.move_to(0.0, h * k / 4.0).line_to(w, h * k / 4.0);
        }
        p.stroke().line_dash(&[])
    })
    .absolute()
    .inset(space::S0);
    let lobe = move |i: usize| {
        let (w, h) = (wide.get(), tall());
        let (x, y) = nodes[i];
        canvas(move || {
            let steps = (w / stroke::BORDER.0).max(2.0) as usize * 2;
            let at = |s: usize| {
                let x = s as f32 / steps as f32 * w * 2.0;
                (x, h / 2.0 - shape(i, (x - w) / w) * h / 2.0)
            };
            let mut p = Painter::new().global_alpha(0.25).fill_color(nsh_core::prelude::color(tint(i))).begin_path().move_to(0.0, h / 2.0);
            for s in 0..=steps {
                let (x, y) = at(s);
                p = p.line_to(x, y);
            }
            p = p.line_to(w * 2.0, h / 2.0).close_path().fill().global_alpha(1.0).stroke_color(nsh_core::prelude::color(tint(i))).line_width(stroke::HAIRLINE.0).begin_path().move_to(0.0, at(0).1);
            for s in 1..=steps {
                let (x, y) = at(s);
                p = p.line_to(x, y);
            }
            p.stroke()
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
        let steps = (w / stroke::BORDER.0).max(2.0) as usize;
        let line = if inverse() { color::inverse_foreground() } else { color::foreground() };
        let at = |s: usize| {
            let x = s as f32 / steps as f32;
            let g: f32 = (0..BANDS).map(|i| b[i].1 * shape(i, x - b[i].0)).sum::<f32>().clamp(-1.0, 1.0);
            (x * w, h / 2.0 - g * h / 2.0)
        };
        let mut p = Painter::new().stroke_color(nsh_core::prelude::color(line)).line_width(stroke::BORDER.0).begin_path().move_to(0.0, at(0).1);
        for s in 1..=steps {
            let (x, y) = at(s);
            p = p.line_to(x, y);
        }
        p.stroke()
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
        on_key_with("right", keys.clone(), move |_| commit(i, now().0 + NUDGE, now().1));
        on_key_with("left", keys.clone(), move |_| commit(i, now().0 - NUDGE, now().1));
        on_key_with("up", keys.clone(), move |_| commit(i, now().0, now().1 + GAIN_STEP));
        on_key_with("down", keys.clone(), move |_| commit(i, now().0, now().1 - GAIN_STEP));
        on_key_with("b", keys.clone(), move |_| flip());
    });
    let readout = move || {
        let i = chosen.get();
        let (share, gain) = bands.get()[i];
        let hz = hertz(share);
        let freq = if hz >= 1000.0 { format!("{:.1}K", hz / 1000.0) } else { format!("{hz:.0}") };
        SharedString::from(word(0).replace("{band}", &name(i)).replace("{freq}", &freq).replace("{gain}", &format!("{:+.1}", gain * RANGE)))
    };
    let dot = space::S4.0;
    let node = move |i: usize| {
        let (x, y) = nodes[i];
        state_transition(view())
            .role(AccessibilityRole::Adjustable)
            .focusable(true)
            .label(move || SharedString::from(word(2).replace("{band}", &name(i))))
            .accessibility_value(move || Some(nsh_core::AccessibilityValue { min: Some(-RANGE), max: Some(RANGE), now: Some(bands.get()[i].1 * RANGE), text: Some(readout().to_string().into()), ..Default::default() }))
            .on_focus(move || {
                focus.set(Some(i));
                chosen.set(i);
            })
            .on_blur(move || focus.set(None))
            .absolute()
            .left(px(-dot / 2.0) + stroke::BORDER)
            .top(px(-dot / 2.0) + stroke::BORDER)
            .size(px(dot))
            .rounded(radius::PILL)
            .border(stroke::BORDER)
            .border_color(move || if chosen.get() == i { color::foreground() } else { tint(i) })
            .bg(move || tint(i))
            .hit_slop(touch_slop(nsh_core::Size::new(px(dot), px(dot))))
            .focus_visible(|s| s.border_color(color::ring))
            .bind_transform(TransformKind::TranslateX, &x)
            .bind_transform(TransformKind::TranslateY, &y)
            .pan_values(Some(&x), Some(&y))
            .on_pan_start(move |_: &PanEvent| {
                chosen.set(i);
                animate(&sum_alpha, 0.3, motion::FAST, motion::OUT);
            })
            .on_pan_end(move |e: &PanEvent| {
                let (nx, ny) = (e.value_x.expect("an EQ node's pan binds X"), e.value_y.expect("an EQ node's pan binds Y"));
                commit(i, nx / wide.get_untracked().max(1.0), 1.0 - ny / (tall() / 2.0));
            })
    };
    let plot = view()
        .relative()
        .w_full()
        .h(move || px(tall()))
        .overflow_hidden()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if inverse() { color::inverse() } else { color::card() })
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(grid)
        .child(view().absolute().inset(space::S0).origin_center().bind_transform(TransformKind::ScaleY, &live).child(dynamic(move || view().absolute().inset(space::S0).children((0..BANDS).map(lobe)).into_element())).child(sum));
    let screen = view().relative().w_full().child(plot).children((0..BANDS).map(node));
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .gap(space::S3)
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(space::S2)
                .child(view().flex_row().items_center().gap(space::S2).child(view().size(space::S2).rounded(radius::PILL).bg(move || tint(chosen.get()))).child(typeset(text(readout), text::LABEL).text_color(color::foreground)))
                .child(
                    toggle_button()
                        .label(Prop::bind(move || word(1)))
                        .pressed(Prop::bind(move || bypass.get()))
                        .variant(ToggleButtonVariant::Accent)
                        .size(Size::Small)
                        .on_change(move |_: &bool| flip()),
                ),
        )
        .child(screen)
}
