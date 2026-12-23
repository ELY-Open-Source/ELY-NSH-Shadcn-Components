//! 0346 EnvelopeEditor: an ADSR outline with three breakpoints that follow the finger natively and snap the curve on release; a tap on the field fires a gate whose dot rides the curve at the envelope's real timing on the render thread (reference image 5 0346 ENVELOPE grid, image 1 hatch).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of an [`EnvelopeEditor`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum EnvelopeEditorVariant {
    /// Bone screen, ink curve (image 5 0346 ENVELOPE).
    #[default]
    Outline,
    /// Ink screen, accent curve.
    Inverse,
}

/// The props of [`EnvelopeEditor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EnvelopeEditorProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// Attack, decay and release in seconds up to 2, and the sustain level from 0 to 1, in A D S R order.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// The four stage letters, the readout with `{stage}` and `{value}`, and the breakpoint name with `{stage}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<EnvelopeEditorVariant>,
    /// The screen height: 96, 128 or 192 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What an [`EnvelopeEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EnvelopeEditorEvent {
    /// A stage changed: 0 attack, 1 decay, 2 sustain, 3 release, and its new value.
    #[args(stage, value)]
    Change(u32, f32),
}

/// The longest attack, decay or release, in seconds.
const LONGEST: f32 = 2.0;
/// One arrow-key step of a time, in seconds, or of the sustain level.
const NUDGE: f32 = 0.02;

/// An envelope editor: drag a breakpoint, or focus it and use the arrows; tap the field to hear the gate.
#[component]
pub fn EnvelopeEditor(props: EnvelopeEditorProps, cx: Scope<EnvelopeEditorEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S9.0 + space::S6.0,
        Size::Default => space::S9.0 * 2.0,
        Size::Large => space::S9.0 * 3.0,
    };
    let inverse = move || props.variant.get() == EnvelopeEditorVariant::Inverse;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let (adsr, wide, active) = (signal([0.1f32, 0.3, 0.6, 0.5]), signal(0.0f32), signal(None::<usize>));
    effect(move || {
        let v = props.values.get();
        let at = |i: usize, d: f32| v.get(i).copied().unwrap_or(d);
        adsr.set([at(0, 0.1).clamp(0.0, LONGEST), at(1, 0.3).clamp(0.0, LONGEST), at(2, 0.6).clamp(0.0, 1.0), at(3, 0.5).clamp(0.0, LONGEST)]);
    });
    let quarter = move || wide.get() / 4.0;
    let corners = move || {
        let ([a, d, s, r], q, h) = (adsr.get(), quarter(), tall());
        let p1 = a / LONGEST * q;
        let p2 = p1 + d / LONGEST * q;
        let p3 = p2 + q;
        [(0.0, h), (p1, 0.0), (p2, (1.0 - s) * h), (p3, (1.0 - s) * h), (p3 + r / LONGEST * q, h)]
    };
    let (attack_x, decay_x, decay_y, release_x, hold_x) = (animated_value(0.0), animated_value(0.0), animated_value(0.0), animated_value(0.0), animated_value(0.0));
    effect(move || {
        let c = corners();
        animate(&attack_x, c[1].0, motion::FAST, motion::OUT);
        animate(&decay_x, c[2].0, motion::FAST, motion::OUT);
        animate(&decay_y, c[2].1, motion::FAST, motion::OUT);
        animate(&release_x, c[4].0 - c[3].0, motion::FAST, motion::OUT);
        animate(&hold_x, c[3].0, motion::FAST, motion::OUT);
    });
    let set = move |stage: usize, value: f32| {
        let mut v = adsr.get_untracked();
        v[stage] = if stage == 2 { value.clamp(0.0, 1.0) } else { value.clamp(0.0, LONGEST) };
        adsr.set(v);
        cx.emit(EnvelopeEditorEvent::Change(stage as u32, v[stage]));
    };
    let line = move || if inverse() { color::inverse_accent() } else { color::foreground() };
    let curve = canvas(move || {
        let (c, w, h) = (corners(), wide.get(), tall());
        let grid = if inverse() { color::inverse_line() } else { color::border() };
        let mut p = Painter::new().stroke_color(nsh_core::prelude::color(grid)).line_width(stroke::HAIRLINE.0).line_dash(&[space::S1, space::S1]).begin_path();
        for (x, _) in &c[1..4] {
            p = p.move_to(*x, 0.0).line_to(*x, h);
        }
        p = p.move_to(0.0, h / 2.0).line_to(w, h / 2.0).stroke().line_dash(&[]);
        p = p.fill_color(nsh_core::prelude::color(color::hatch())).begin_path().move_to(c[0].0, c[0].1);
        for (x, y) in &c[1..] {
            p = p.line_to(*x, *y);
        }
        p = p.close_path().fill().stroke_color(nsh_core::prelude::color(line())).line_width(stroke::BORDER.0).begin_path().move_to(c[0].0, c[0].1);
        for (x, y) in &c[1..] {
            p = p.line_to(*x, *y);
        }
        p.stroke()
    })
    .absolute()
    .inset(space::S0);
    let rider = (animated_value(0.0), animated_value(0.0), animated_value(0.0));
    let gate = move || {
        let (x, y, lamp) = rider;
        let ([a, d, _, r], c) = (adsr.get_untracked(), corners());
        let total = (a + d + r) * 1000.0 + motion::HOLD;
        if reduce_motion() || total <= 0.0 {
            return;
        }
        let marks = [0.0, a * 1000.0, (a + d) * 1000.0, (a + d) * 1000.0 + motion::HOLD, total];
        let timing = KeyframeTiming::new(total).easing(motion::LINEAR);
        x.keyframes(marks.iter().zip(c.iter()).map(|(t, (px, _))| Keyframe::at(t / total, *px)), timing.clone());
        y.keyframes(marks.iter().zip(c.iter()).map(|(t, (_, py))| Keyframe::at(t / total, *py)), timing.clone());
        lamp.keyframes([Keyframe::at(0.0, 1.0), Keyframe::at(marks[3] / total, 1.0), Keyframe::at(1.0, 0.0)], timing);
    };
    let focused = signal(None::<usize>);
    effect(move || {
        let Some(point) = focused.get() else {
            return;
        };
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        let time = [0usize, 1, 3][point];
        on_key_with("right", keys.clone(), move |_| set(time, adsr.get_untracked()[time] + NUDGE));
        on_key_with("left", keys.clone(), move |_| set(time, adsr.get_untracked()[time] - NUDGE));
        if point == 1 {
            on_key_with("up", keys.clone(), move |_| set(2, adsr.get_untracked()[2] + NUDGE));
            on_key_with("down", keys.clone(), move |_| set(2, adsr.get_untracked()[2] - NUDGE));
        }
        on_key_with("g", keys.clone(), move |_| gate());
    });
    let readout = move || {
        let stage = active.get()?;
        let v = adsr.get()[stage];
        Some(SharedString::from(word(4).replace("{stage}", &word(stage)).replace("{value}", &format!("{v:.2}"))))
    };
    let lit = move || if inverse() { color::signal() } else { color::accent() };
    let point = move |index: usize, x: AnimatedValue, y: Option<AnimatedValue>, base: Option<AnimatedValue>| {
        let stage = [0usize, 1, 3][index];
        let dot = space::S3.0;
        let mut node = state_transition(view())
            .role(AccessibilityRole::Adjustable)
            .focusable(true)
            .label(move || SharedString::from(word(5).replace("{stage}", &word(stage))))
            .accessibility_value(move || Some(nsh_core::AccessibilityValue { min: Some(0.0), max: Some(LONGEST), now: Some(adsr.get()[stage]), text: Some(format!("{:.2}", adsr.get()[stage]).into()), ..Default::default() }))
            .on_focus(move || {
                focused.set(Some(index));
                active.set(Some(stage));
            })
            .on_blur(move || focused.set(None))
            .absolute()
            .left(px(-dot / 2.0))
            .top(move || px(if index == 0 { -dot / 2.0 } else if index == 2 { tall() - dot / 2.0 } else { -dot / 2.0 }))
            .size(px(dot))
            .rounded(radius::KEY)
            .border(stroke::BORDER)
            .border_color(line)
            .bg(move || if inverse() { color::inverse() } else { color::card() })
            .hit_slop(touch_slop(nsh_core::Size::new(px(dot), px(dot))))
            .focus_visible(|s| s.bg(color::accent).border_color(color::ring))
            .on_pan_start(move |_: &PanEvent| active.set(Some(stage)));
        node = match &base {
            Some(b) => node.bind_transform(TransformKind::TranslateX, &x.add(b)),
            None => node.bind_transform(TransformKind::TranslateX, &x),
        };
        if let Some(y) = &y {
            node = node.bind_transform(TransformKind::TranslateY, y).pan_values(Some(&x), Some(y)).on_pan_end(move |e: &PanEvent| {
                let q = quarter().max(1.0);
                let p1 = adsr.get_untracked()[0] / LONGEST * q;
                set(1, (e.value_x.expect("the decay point's pan binds X") - p1) / q * LONGEST);
                set(2, 1.0 - e.value_y.expect("the decay point's pan binds Y") / tall());
            });
        } else {
            node = node.pan_values(Some(&x), None).on_pan_end(move |e: &PanEvent| {
                let q = quarter().max(1.0);
                set(stage, e.value_x.expect("a breakpoint's pan binds X") / q * LONGEST);
            });
        }
        node
    };
    let (x, y, lamp) = rider;
    let field = view()
        .relative()
        .w_full()
        .h(move || px(tall()))
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .on_press_up(move |_: &PressEvent| gate())
        .child(curve)
        .child(
            view()
                .absolute()
                .left(px(-space::S1.0))
                .top(px(-space::S1.0))
                .size(space::S2)
                .rounded(radius::PILL)
                .bg(lit)
                .bind_opacity(&lamp)
                .bind_transform(TransformKind::TranslateX, &x)
                .bind_transform(TransformKind::TranslateY, &y),
        )
        .child(point(0, attack_x, None, None))
        .child(point(1, decay_x, Some(decay_y), None))
        .child(point(2, release_x, None, Some(hold_x)));
    let letters = move || {
        let c = corners();
        view()
            .relative()
            .w_full()
            .h(space::S3)
            .children((0..4).map(move |i| {
                let (from, to) = (c[i].0, c[i + 1].0);
                typeset(text(move || word(i)), text::MICRO).absolute().top(space::S0).left(px((from + to) / 2.0 - space::S1.0)).text_color(move || if active.get() == Some(i) { lit() } else { color::muted_foreground() })
            }))
            .into_element()
    };
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .gap(space::S2)
        .child(view().h(space::S4).child(dynamic(move || readout().map(|r| typeset(text(r), text::LABEL).text_color(color::foreground)))))
        .child(
            view()
                .w_full()
                .h(move || touch_height(px(tall() + space::S6.0)))
                .p(space::S3)
                .rounded(radius::MICRO)
                .border(stroke::BORDER)
                .border_color(color::foreground)
                .bg(move || if inverse() { color::inverse() } else { color::card() })
                .child(field),
        )
        .child(view().px(space::S3).child(dynamic(letters)))
}
