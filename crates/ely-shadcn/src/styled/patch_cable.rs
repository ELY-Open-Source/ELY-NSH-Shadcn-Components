//! 0355 PatchCable: a cable hanging from one jack of a row to another; its plug slides along the row and the cable follows.

use nsh_core::{PointerEvents, TransformKind, canvas::LineCap, element::CanvasArg, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    motion::{spring, state_transition},
    styled::{knob::paint, look::ringed, text::{fill_or, typeset}},
    tokens::{color, motion, radius, shadow, space, stroke, text},
};

/// The color of a [`PatchCable`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PatchCableVariant {
    /// The primary color.
    #[default]
    Default,
    /// The first chart color, to tell it from other cables.
    Chart,
    /// Gray, for a cable that matters less.
    Muted,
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
    /// The color.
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

/// The side of a jack and that of a plug in it.
const JACK: Points = space::S8;
const PLUG: Points = space::S5;

/// How far the middle of a jack stands under the top of its name.
const MIDDLE: f32 = text::CAPTION.line_height.0 + space::S2.0 + JACK.0 / 2.0;

/// How deep a curve hangs as a share of the depth of its control points.
const HANG: f32 = 0.75;

/// A jack, empty until something is drawn over it; it answers the pointer and the focus of the group around it.
pub(crate) fn socket(side: impl Fn() -> Points + 'static) -> View {
    let hole = view().size(space::S2).rounded(radius::FULL).bg(color::input);
    state_transition(view())
        .size(side)
        .items_center()
        .justify_center()
        .rounded(radius::FULL)
        .border(stroke::BORDER)
        .border_color(color::input)
        .bg(color::card)
        .shadow(shadow::XS)
        .group_hover(|s| s.bg(color::accent))
        .group_focus_visible(ringed)
        .child(hole)
}

/// Drag the plug or tap a jack; with the plug focused the arrows move it a jack.
#[component]
pub fn PatchCable(props: PatchCableProps, cx: Scope<PatchCableEvent>) -> impl IntoElement {
    let pitch = move || match props.size.get() {
        Size::Small => space::S12.0,
        Size::Default => space::S16.0,
        Size::Large => space::S16.0 + space::S4.0,
    };
    let jack_name = move |i: usize| props.jacks.with(|j| j.get(i).cloned().unwrap_or_default());
    let count = move || props.jacks.with(Vec::len);
    // A cable needs two jacks to run between.
    let runs = move || count() > 1;
    let (from, to) = (signal(0usize), signal(1usize));
    effect(move || {
        let v = props.values.get();
        let n = count();
        if n < 2 {
            return;
        }
        let f = (v.first().copied().unwrap_or(0) as usize).min(n - 1);
        let t = (v.get(1).copied().unwrap_or(1) as usize).min(n - 1);
        from.set(f);
        to.set(if t == f { (f + 1) % n } else { t });
    });
    let x_of = move |i: usize| (i as f32 + 0.5) * pitch();
    let (plug, swing) = (animated_value(untracked(move || x_of(to.get()))), animated_value(1.0));
    effect(move || spring(&plug, x_of(to.get()), motion::SNAP));
    let land = move |at: usize| {
        if !runs() {
            return;
        }
        let at = at.min(count() - 1);
        let at = if at == from.get_untracked() { to.get_untracked() } else { at };
        to.set(at);
        spring(&plug, x_of(at), motion::SNAP);
        cx.emit(PatchCableEvent::Change(from.get_untracked() as u32, at as u32));
        if reduce_motion() {
            return;
        }
        let sway = |k: usize| if k == 0 || k == SWINGS { 0.0 } else { 0.3 * (-0.6 * k as f32).exp() * if k % 2 == 1 { 1.0 } else { -1.0 } };
        swing.keyframes((0..=SWINGS).map(|k| Keyframe::at(k as f32 / SWINGS as f32, 1.0 + sway(k))), KeyframeTiming::new(motion::EMPHASIS * 2.0).easing(motion::OUT));
    };
    let tone = move || match props.variant.get() {
        PatchCableVariant::Default => color::primary(),
        PatchCableVariant::Chart => color::chart_1(),
        PatchCableVariant::Muted => color::muted_foreground(),
    };
    let cable = move || canvas(move || {
        let anchor = x_of(from.get());
        let low = swing.mul(pitch() / HANG).add(MIDDLE);
        Painter::new()
            .stroke_color(paint(tone()))
            .line_width(stroke::RING.0)
            .line_cap(LineCap::Round)
            .begin_path()
            .move_to(anchor, MIDDLE)
            .bezier_curve_to(Point::new(CanvasArg::from(anchor), CanvasArg::from(&low)), Point::new(CanvasArg::from(&plug), CanvasArg::from(&low)), Point::new(CanvasArg::from(&plug), CanvasArg::from(MIDDLE)))
            .stroke()
    })
    .absolute()
    .inset(space::S0)
    .pointer_events(PointerEvents::None);
    let jack = move |i: usize| {
        view()
            .role(AccessibilityRole::Button)
            .focusable(true)
            .label(move || jack_name(i))
            .on_press(move || land(i))
            .group()
            .w(px(pitch()))
            .items_center()
            .gap(space::S2)
            .child(typeset(text(move || jack_name(i)).number_of_lines(1), text::CAPTION).text_color(color::muted_foreground))
            .child(socket(|| JACK))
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
    let end = move || view().absolute().top(px(MIDDLE) - PLUG / 2.0).size(PLUG).items_center().justify_center().rounded(radius::FULL).bg(tone).child(view().size(space::S1_5).rounded(radius::FULL).bg(color::card));
    let head = move || state_transition(end())
        .role(AccessibilityRole::Adjustable)
        .focusable(true)
        .label(move || fill_or(props.label.get(), &props.labels.with(|l| l.first().cloned().unwrap_or_default()), &[("from", &jack_name(from.get())), ("to", &jack_name(to.get()))]))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .left(-PLUG / 2.0)
        .hit_slop(touch_slop(nsh_core::Size::new(PLUG, PLUG)))
        .cursor(Cursor::Grab)
        .shadow(shadow::SM)
        .focus_visible(ringed)
        .bind_transform(TransformKind::TranslateX, &plug)
        .pan_values(Some(&plug), None)
        .on_pan_end(move |e: &PanEvent| land((e.value_x.expect("the plug's pan binds X") / pitch()).floor().max(0.0) as usize));
    let root = move || end().left(move || px(x_of(from.get())) - PLUG / 2.0).pointer_events(PointerEvents::None);
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .relative()
        .w(move || px(pitch() * count() as f32))
        .h(move || px(MIDDLE + pitch() + space::S4.0))
        .child(dynamic(move || view().flex_row().children((0..props.jacks.with(Vec::len)).map(jack)).into_element()))
        .child(when(runs, cable))
        .child(when(runs, root))
        .child(when(runs, head))
}
