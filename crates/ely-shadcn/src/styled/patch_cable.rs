//! 0355 PatchCable: one sagging cable from a fixed jack to a plug on a jack row; the plug slides along the row natively and the cable stretches with it on the render thread, a release snaps it into the nearest jack and the slack swings to rest (reference image 2 module headers, image 5 graticule).

use nsh_core::{PointerEvents, TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`PatchCable`]; `accent` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PatchCableVariant {
    /// A vermilion cable.
    #[default]
    Accent,
    /// A signal cable.
    Signal,
    /// An ink cable.
    Ink,
}

/// The props of [`PatchCable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PatchCableProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The jack names, left to right.
    #[prop(default)]
    pub jacks: Prop<Vec<SharedString>>,
    /// The jack the cable leaves and the jack its plug sits in.
    #[prop(default)]
    pub values: Prop<Vec<u32>>,
    /// The plug name with `{from}` and `{to}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PatchCableVariant>,
    /// The jack pitch: 48, 64 or 80 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`PatchCable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PatchCableEvent {
    /// The plug moved to another jack.
    #[args(from, to)]
    Change(u32, u32),
}

/// Swing keyframes after the plug lands.
const SWINGS: usize = 6;

/// A patch cable: drag the plug or tap a jack; with the plug focused the arrows move it a jack.
#[component]
pub fn PatchCable(props: PatchCableProps, cx: Scope<PatchCableEvent>) -> impl IntoElement {
    let pitch = move || match props.size.get() {
        Size::Small => space::S12.0,
        Size::Default => space::S16.0,
        Size::Large => space::S16.0 + space::S4.0,
    };
    let jack_name = move |i: usize| props.jacks.with(|j| j.get(i).cloned().unwrap_or_default());
    let count = move || props.jacks.with(Vec::len).max(2);
    let (from, to) = (signal(0usize), signal(1usize));
    effect(move || {
        let v = props.values.get();
        let n = count();
        let f = (v.first().copied().unwrap_or(0) as usize).min(n - 1);
        let t = (v.get(1).copied().unwrap_or(1) as usize).min(n - 1);
        from.set(f);
        to.set(if t == f { (f + 1) % n } else { t });
    });
    let x_of = move |i: usize| (i as f32 + 0.5) * pitch();
    let sag = move || pitch() * 1.5;
    let (plug, swing) = (animated_value(0.0), animated_value(1.0));
    effect(move || animate(&plug, x_of(to.get()), motion::BASE, motion::OUT));
    let land = move |at: usize| {
        let at = at.min(count() - 1);
        let at = if at == from.get_untracked() { to.get_untracked() } else { at };
        to.set(at);
        animate(&plug, x_of(at), motion::FAST, motion::OUT);
        cx.emit(PatchCableEvent::Change(from.get_untracked() as u32, at as u32));
        if reduce_motion() {
            return;
        }
        swing.keyframes((0..=SWINGS).map(|k| Keyframe::at(k as f32 / SWINGS as f32, 1.0 + if k == SWINGS { 0.0 } else { 0.3 * (-0.6 * k as f32).exp() * if k % 2 == 0 { 1.0 } else { -1.0 } })), KeyframeTiming::new(motion::EMPHASIS * 2.0).easing(motion::OUT));
    };
    let tone = move || match props.variant.get() {
        PatchCableVariant::Accent => color::primary(),
        PatchCableVariant::Signal => color::success(),
        PatchCableVariant::Ink => color::foreground(),
    };
    let cable = move || {
        let (unit, depth, anchor) = (pitch(), sag(), x_of(from.get()));
        canvas(move || {
            let steps = 24;
            let mut p = Painter::new().stroke_color(nsh_core::prelude::color(tone())).line_width(space::S1.0).begin_path().move_to(0.0, 0.0);
            for s in 1..=steps {
                let t = s as f32 / steps as f32;
                p = p.line_to(t * unit, 4.0 * depth * t * (1.0 - t));
            }
            p.stroke()
        })
        .absolute()
        .left(px(anchor))
        .top(px(pitch() / 2.0))
        .w(px(unit))
        .h(px(depth + space::S1.0))
        .origin_top_left()
        .pointer_events(PointerEvents::None)
        .bind_transform(TransformKind::ScaleX, &plug.sub(anchor).div(unit))
        .bind_transform(TransformKind::ScaleY, &swing)
        .into_element()
    };
    let jack = move |i: usize| {
        let x = x_of(i);
        state_transition(view())
            .role(AccessibilityRole::Button)
            .focusable(true)
            .label(move || jack_name(i))
            .on_press(move || land(i))
            .absolute()
            .left(px(x - pitch() / 2.0))
            .top(space::S0)
            .w(px(pitch()))
            .items_center()
            .gap(space::S1)
            .hit_slop(touch_slop(nsh_core::Size::new(px(pitch()), px(pitch()))))
            .focus_visible(|s| s.bg(color::muted))
            .child(
                canvas(|| {
                    let (c, ring) = (space::S8.0 / 2.0, nsh_core::prelude::color(color::foreground()));
                    Painter::new().fill_color(nsh_core::prelude::color(color::card())).begin_path().arc(c, c, c - stroke::BORDER.0, 0.0, std::f32::consts::TAU).fill().stroke_color(ring).line_width(stroke::LINE.0).stroke().fill_color(ring).begin_path().arc(c, c, space::S3.0 / 2.0, 0.0, std::f32::consts::TAU).fill()
                })
                .size(space::S8),
            )
            .child(typeset(text(move || jack_name(i)), text::CAPTION).text_color(color::muted_foreground))
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        let step = move |by: i32| {
            let n = count() as i32;
            let mut at = to.get_untracked() as i32 + by;
            if at == from.get_untracked() as i32 {
                at += by;
            }
            if (0..n).contains(&at) {
                land(at as usize);
            }
        };
        on_key_with("right", keys.clone(), move |_| step(1));
        on_key_with("left", keys.clone(), move |_| step(-1));
    });
    let head = space::S8.0;
    let plug_view = state_transition(view())
        .role(AccessibilityRole::Adjustable)
        .focusable(true)
        .label(move || SharedString::from(props.labels.with(|l| l.first().cloned().unwrap_or_default()).replace("{from}", &jack_name(from.get())).replace("{to}", &jack_name(to.get()))))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .absolute()
        .left(px(-head / 2.0))
        .top(move || px(pitch() / 2.0 - head / 2.0))
        .size(px(head))
        .rounded(radius::SM)
        .bg(tone)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .hit_slop(touch_slop(nsh_core::Size::new(px(head), px(head))))
        .focus_visible(|s| s.border_color(color::ring))
        .bind_transform(TransformKind::TranslateX, &plug)
        .pan_values(Some(&plug), None)
        .on_pan_end(move |e: &PanEvent| land((e.value_x.expect("the plug's pan binds X") / pitch()).floor().max(0.0) as usize));
    let socket = move || {
        let a = x_of(from.get());
        view().absolute().left(px(a - head / 2.0)).top(move || px(pitch() / 2.0 - head / 2.0)).size(px(head)).rounded(radius::SM).bg(tone).border(stroke::BORDER).border_color(color::foreground).pointer_events(PointerEvents::None).into_element()
    };
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .relative()
        .w(move || px(pitch() * count() as f32))
        .h(move || px(pitch() + sag()))
        .child(dynamic(move || view().absolute().inset(space::S0).pointer_events(PointerEvents::BoxNone).children((0..props.jacks.with(Vec::len)).map(jack)).into_element()))
        .child(dynamic(cable))
        .child(dynamic(socket))
        .child(plug_view)
}
