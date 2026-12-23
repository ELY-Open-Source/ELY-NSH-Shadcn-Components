//! 0356 PatchBay: a row of outputs over a row of inputs; tapping an output arms it with a blinking ring, tapping an input drops a cable that bounces into place on the render thread, and tapping a patched input pulls it (reference image 2 module headers, image 9 chart tints).

use nsh_core::{PointerEvents, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    motion::state_transition,
    styled::{
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`PatchBay`]; `bone` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PatchBayVariant {
    /// Bone panel with ink jacks.
    #[default]
    Bone,
    /// Ink panel with bone jacks.
    Ink,
}

/// The props of [`PatchBay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PatchBayProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The output names.
    #[prop(default)]
    pub outputs: Prop<Vec<SharedString>>,
    /// The input names.
    #[prop(default)]
    pub inputs: Prop<Vec<SharedString>>,
    /// The patches as flat output and input pairs.
    #[prop(default)]
    pub values: Prop<Vec<u32>>,
    /// The output and input row legends, the hint, the patch name with `{from}` and `{to}`, and the clear key name.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PatchBayVariant>,
    /// The jack pitch: 48, 64 or 80 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`PatchBay`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PatchBayEvent {
    /// An output was patched to an input.
    #[args(output, input)]
    Patch(u32, u32),
    /// An input was unpatched.
    #[args(input)]
    Unpatch(u32),
    /// Every patch was cleared.
    Clear,
}

/// Bounce keyframes of a new cable.
const BOUNCES: usize = 5;

/// The chart tint of output `i`.
fn tint(i: usize) -> AdaptiveColor {
    match i % 5 {
        0 => color::chart_1(),
        1 => color::chart_2(),
        2 => color::chart_3(),
        3 => color::chart_4(),
        _ => color::chart_5(),
    }
}

/// A patch bay, its jack field scrolling sideways where it outruns the width: tap an output, then an input; tap a patched input to pull its cable.
#[component]
pub fn PatchBay(props: PatchBayProps, cx: Scope<PatchBayEvent>) -> impl IntoElement {
    let pitch = move || match props.size.get() {
        Size::Small => space::S8.0,
        Size::Default => space::S9.0,
        Size::Large => space::S9.0 + space::S4.0,
    };
    let ink = move || props.variant.get() == PatchBayVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let outs = move || props.outputs.with(Vec::len);
    let ins = move || props.inputs.with(Vec::len);
    let out_name = move |i: usize| props.outputs.with(|n| n.get(i).cloned().unwrap_or_default());
    let in_name = move |i: usize| props.inputs.with(|n| n.get(i).cloned().unwrap_or_default());
    let (links, armed, newest) = (signal(Vec::<(usize, usize)>::new()), signal(None::<usize>), signal(None::<(usize, usize)>));
    effect(move || {
        let v = props.values.get();
        links.set(v.chunks_exact(2).map(|p| (p[0] as usize, p[1] as usize)).filter(|&(o, i)| o < outs() && i < ins()).collect());
    });
    let (blink, drop) = (animated_value(0.0), animated_value(1.0));
    effect(move || {
        if armed.get().is_some() && !reduce_motion() {
            blink.keyframes([Keyframe::at(0.0, 1.0), Keyframe::at(0.5, 0.2), Keyframe::at(1.0, 1.0)], KeyframeTiming::new(motion::PULSE / 2.0).easing(motion::LINEAR).infinite());
        } else {
            blink.stop();
            blink.set(if armed.get().is_some() { 1.0 } else { 0.0 });
        }
    });
    let tap_out = move |o: usize| armed.set(if armed.get_untracked() == Some(o) { None } else { Some(o) });
    let tap_in = move |i: usize| {
        if let Some(o) = armed.get_untracked() {
            let mut l = links.get_untracked();
            l.retain(|&(_, k)| k != i);
            l.push((o, i));
            links.set(l);
            armed.set(None);
            newest.set(Some((o, i)));
            cx.emit(PatchBayEvent::Patch(o as u32, i as u32));
            if !reduce_motion() {
                drop.keyframes((0..=BOUNCES).map(|k| Keyframe::at(k as f32 / BOUNCES as f32, if k == 0 { 0.0 } else { 1.0 + if k == BOUNCES { 0.0 } else { 0.25 * (-0.7 * k as f32).exp() * if k % 2 == 1 { 1.0 } else { -1.0 } } })), KeyframeTiming::new(motion::EMPHASIS).easing(motion::OUT));
            }
            return;
        }
        if links.with(|l| l.iter().any(|&(_, k)| k == i)) {
            links.update(|l| l.retain(|&(_, k)| k != i));
            cx.emit(PatchBayEvent::Unpatch(i as u32));
        }
    };
    let row_gap = move || pitch() * 1.5;
    let cx_of = move |i: usize| (i as f32 + 0.5) * pitch();
    let curve = move |p: Painter, o: usize, i: usize, h: f32| {
        let (x0, x1, y0) = (cx_of(o), cx_of(i), pitch() / 2.0);
        let steps = 20;
        let mut p = p.stroke_color(nsh_core::prelude::color(tint(o))).line_width(stroke::BORDER.0 * 2.0).begin_path().move_to(x0, y0);
        for s in 1..=steps {
            let t = s as f32 / steps as f32;
            p = p.line_to(x0 + (x1 - x0) * t, y0 + (h - y0) * t + pitch() * 0.6 * 4.0 * t * (1.0 - t));
        }
        p.stroke()
    };
    let cables = move || {
        let (l, fresh, h) = (links.get(), newest.get(), row_gap() + pitch() / 2.0);
        let w = pitch() * outs().max(ins()) as f32;
        let settled = canvas(move || l.iter().filter(|&&pair| Some(pair) != fresh).fold(Painter::new(), |p, &(o, i)| curve(p, o, i, h))).absolute().inset(space::S0).pointer_events(PointerEvents::None);
        let falling = fresh.map(|(o, i)| canvas(move || curve(Painter::new(), o, i, h)).absolute().top(space::S0).left(space::S0).w(px(w)).h(px(h + pitch())).origin_top().pointer_events(PointerEvents::None).bind_transform(TransformKind::ScaleY, &drop));
        view().absolute().inset(space::S0).pointer_events(PointerEvents::None).child(settled).children(falling).into_element()
    };
    let jack = move |i: usize, output: bool| {
        let name = move || if output { out_name(i) } else { in_name(i) };
        let busy = move || links.with(|l| l.iter().any(|&(o, k)| if output { o == i } else { k == i }));
        let source = move || links.with(|l| l.iter().find(|&&(_, k)| k == i).map(|&(o, _)| o));
        let ring = move || if output { tint(i) } else { source().map_or(color::foreground(), tint) };
        state_transition(view())
            .role(AccessibilityRole::Button)
            .focusable(true)
            .label(move || {
                if output {
                    return name();
                }
                match source() {
                    Some(o) => SharedString::from(word(3).replace("{from}", &out_name(o)).replace("{to}", &name())),
                    None => name(),
                }
            })
            .accessibility_state(move || AccessibilityState { selected: output && armed.get() == Some(i), ..AccessibilityState::default() })
            .on_press(move || if output { tap_out(i) } else { tap_in(i) })
            .w(move || px(pitch()))
            .items_center()
            .gap(space::S1)
            .hit_slop(move || touch_slop(nsh_core::Size::new(px(pitch()), px(pitch()))))
            .focus_visible(|s| s.bg(color::muted))
            .child(
                view()
                    .relative()
                    .size(space::S6)
                    .items_center()
                    .justify_center()
                    .rounded(radius::PILL)
                    .border(stroke::BORDER)
                    .border_color(ring)
                    .bg(color::card)
                    .child(view().size(space::S3).rounded(radius::PILL).bg(move || if busy() { ring() } else { color::foreground() }))
                    .child(dynamic(move || (output && armed.get() == Some(i)).then(|| view().absolute().inset(px(-space::S1.0)).rounded(radius::PILL).border(stroke::BORDER).border_color(color::accent).bind_opacity(&blink)))),
            )
            .child(typeset(text(name), text::MICRO).text_color(move || if ink() { color::inverse_foreground() } else { color::foreground() }))
    };
    let legend = move |i: usize| typeset(text(move || word(i)), text::MICRO).text_color(move || if ink() { color::inverse_foreground() } else { color::muted_foreground() });
    let field = view()
        .relative()
        .gap(move || px(row_gap() - pitch()))
        .child(dynamic(move || view().flex_row().children((0..outs()).map(move |i| jack(i, true))).into_element()))
        .child(dynamic(move || view().flex_row().children((0..ins()).map(move |i| jack(i, false))).into_element()))
        .child(dynamic(cables));
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .self_start()
        .max_w(relative(1.0))
        .gap(space::S2)
        .p(space::S3)
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if ink() { color::inverse() } else { color::card() })
        .child(view().flex_row().justify_between().items_center().gap(space::S4).child(legend(0)).child(icon_button().glyph(IconGlyph::Trash).label(Prop::bind(move || word(4))).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || {
            links.set(Vec::new());
            armed.set(None);
            newest.set(None);
            cx.emit(PatchBayEvent::Clear);
        })))
        .child(scroll().horizontal().child(field))
        .child(legend(1))
        .child(typeset(text(move || word(2)), text::BODY).text_color(move || if armed.get().is_some() { color::foreground() } else { color::muted_foreground() }))
}
