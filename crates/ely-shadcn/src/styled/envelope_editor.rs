//! 0346 EnvelopeEditor: attack, decay, sustain and release as one line with three handles; a tap runs a dot along it in real time.

use nsh_core::{TransformKind, canvas::LineJoin, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::{animate, state_transition},
    styled::{
        form::frame,
        knob::paint,
        look::{named, raised, ringed},
        scrubber::THUMB,
        text::{fill, fill_or, typeset},
    },
    tokens::{color, motion, opacity, radius, shadow, space, stroke, text},
};

/// The look of an [`EnvelopeEditor`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum EnvelopeEditorVariant {
    /// In a card.
    #[default]
    Default,
    /// No card around it.
    Plain,
}

/// The props of [`EnvelopeEditor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EnvelopeEditorProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// Attack, decay and release in seconds up to 2, and the sustain level from 0 to 1, in A D S R order.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// The four stage names, the readout with `{stage}` and `{value}`, and the name of a handle with `{stage}`.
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

/// A round handle on a curve, its middle on the corner it is placed at, bordered in `rim`.
pub(crate) fn handle(rim: impl Fn() -> AdaptiveColor + 'static) -> View {
    state_transition(view())
        .absolute()
        .top(-THUMB / 2.0)
        .left(-THUMB / 2.0)
        .size(THUMB)
        .rounded(radius::FULL)
        .border(stroke::LINE)
        .border_color(rim)
        .bg(color::background)
        .shadow(shadow::SM)
        .cursor(Cursor::Grab)
        .hit_slop(touch_slop(size(THUMB, THUMB)))
        .focus_visible(ringed)
}

/// A handle follows the finger and the line catches up as it is let go; with the focus on one, the arrows move it and G runs the dot.
#[component]
pub fn EnvelopeEditor(props: EnvelopeEditorProps, cx: Scope<EnvelopeEditorEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S16.0 + space::S8.0,
        Size::Default => space::S16.0 * 2.0,
        Size::Large => space::S16.0 * 3.0,
    };
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let (adsr, wide, active) = (signal([0.1f32, 0.3, 0.6, 0.5]), signal(0.0f32), signal(None::<usize>));
    effect(move || {
        let v = props.values.get();
        let at = |i: usize, d: f32| v.get(i).copied().filter(|v| v.is_finite()).unwrap_or(d);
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
    let grid = canvas(move || {
        let (pad, w, h) = (space::S4.0, wide.get(), tall());
        let p = Painter::new().stroke_color(paint(color::border())).line_width(stroke::BORDER.0).begin_path();
        let p = [h / 2.0, h].into_iter().fold(p, |p, y| p.move_to(0.0, pad + y).line_to(w + pad * 2.0, pad + y));
        corners()[1..].iter().fold(p, |p, (x, _)| p.move_to(pad + x, 0.0).line_to(pad + x, h + pad * 2.0)).stroke()
    })
    .absolute()
    .inset(-space::S4);
    let curve = canvas(move || {
        let c = corners();
        let along = |p: Painter| c[1..].iter().fold(p.begin_path().move_to(c[0].0, c[0].1), |p, (x, y)| p.line_to(*x, *y));
        let p = along(Painter::new().fill_color(paint(color::primary().opacity(opacity::TINT)))).close_path().fill();
        along(p.stroke_color(paint(color::primary())).line_width(stroke::LINE.0).line_join(LineJoin::Round)).stroke()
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
        on_key_with("right", keys, move |_| set(time, adsr.get_untracked()[time] + NUDGE));
        on_key_with("left", keys, move |_| set(time, adsr.get_untracked()[time] - NUDGE));
        if point == 1 {
            on_key_with("up", keys, move |_| set(2, adsr.get_untracked()[2] + NUDGE));
            on_key_with("down", keys, move |_| set(2, adsr.get_untracked()[2] - NUDGE));
        }
        on_key_with("g", keys, move |_| gate());
    });
    let readout = move |stage: usize| fill(&word(4), &[("stage", &word(stage)), ("value", &format!("{:.2}", adsr.get()[stage]))]);
    let point = move |index: usize, x: AnimatedValue, y: Option<AnimatedValue>, base: Option<AnimatedValue>| {
        let stage = [0usize, 1, 3][index];
        let name = move || fill_or(word(stage), &word(5), &[("stage", &word(stage))]);
        let mut node = handle(color::primary)
            .role(AccessibilityRole::Adjustable)
            .focusable(true)
            .label(name)
            .accessibility_value(move || Some(nsh_core::AccessibilityValue { min: Some(0.0), max: Some(LONGEST), now: Some(adsr.get()[stage]), text: Some(format!("{:.2}", adsr.get()[stage]).into()), ..Default::default() }))
            .on_focus(move || {
                focused.set(Some(index));
                active.set(Some(stage));
            })
            .on_blur(move || focused.set(None))
            .top(move || if index == 2 { px(tall()) - THUMB / 2.0 } else { -THUMB / 2.0 })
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
        .child(grid)
        .child(curve)
        .child(
            view()
                .absolute()
                .left(-space::S1)
                .top(-space::S1)
                .size(space::S2)
                .rounded(radius::FULL)
                .bg(color::primary)
                .bind_opacity(&lamp)
                .bind_transform(TransformKind::TranslateX, &x)
                .bind_transform(TransformKind::TranslateY, &y),
        )
        .child(named(move || word(0), move || point(0, attack_x, None, None)))
        .child(named(move || word(1), move || point(1, decay_x, Some(decay_y), None)))
        .child(named(move || word(3), move || point(2, release_x, None, Some(hold_x))));
    let stages = view().flex_row().flex_wrap().gap_x(space::S4).gap_y(space::S1).children((0..4).map(move |stage| {
        typeset(text(move || readout(stage)), text::BODY).tabular_nums().text_color(move || if active.get() == Some(stage) { color::foreground() } else { color::muted_foreground() })
    }));
    let screen = view()
        .h(move || touch_height(px(tall()) + (space::S4 + stroke::BORDER) * 2.0))
        .p(space::S4)
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(raised)
        .child(field);
    frame(view(), move || props.variant.get() == EnvelopeEditorVariant::Plain).role(AccessibilityRole::Group).label(props.label).gap(space::S4).child(stages).child(screen)
}
