//! 0356 PatchBay: a row of outputs over a row of inputs with the cables between them; tap an output, then an input, to patch.

use nsh_core::{PointerEvents, canvas::LineCap, element::CanvasArg, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        form::frame,
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        knob::paint,
        patch_cable::socket,
        look::named,
        text::{fill_or, measure, typeset},
    },
    tokens::{color, motion, opacity, radius, space, stroke, text},
};

/// The look of a [`PatchBay`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PatchBayVariant {
    /// In a card.
    #[default]
    Default,
    /// No card around it.
    Plain,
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
    /// The headings of the outputs and the inputs, the hint, a patched input's name with `{from}` and `{to}`, and the clear button's name.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PatchBayVariant>,
    /// The least room for a jack: 48, 64 or 80 pt, more where a name needs it; the jacks are 24, 32 or 40 pt.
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

/// The chart color of output `i`.
fn tint(i: usize) -> AdaptiveColor {
    match i % 5 {
        0 => color::chart_1(),
        1 => color::chart_2(),
        2 => color::chart_3(),
        3 => color::chart_4(),
        _ => color::chart_5(),
    }
}

/// Tap a patched input to pull its cable; the jacks scroll sideways where they outrun the width.
#[component]
pub fn PatchBay(props: PatchBayProps, cx: Scope<PatchBayEvent>) -> impl IntoElement {
    let sizes = move || match props.size.get() {
        Size::Small => (space::S12, space::S6),
        Size::Default => (space::S16, space::S8),
        Size::Large => (space::S16 + space::S4, space::S10),
    };
    let side = move || sizes().1;
    let widest = computed(move || {
        let of = |names: Prop<Vec<SharedString>>| names.with(|v| v.iter().map(|n| measure(n, text::CAPTION)).fold(0.0, f32::max));
        of(props.outputs).max(of(props.inputs))
    });
    let pitch = move || sizes().0.0.max(widest.get().ceil() + space::S2.0);
    let plain = move || props.variant.get() == PatchBayVariant::Plain;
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
    // Neither a cable nor a waiting output outlives its jack.
    effect(move || {
        let (outs, ins) = (outs(), ins());
        links.update(|l| l.retain(|&(o, i)| o < outs && i < ins));
        armed.update(|a| *a = a.filter(|o| *o < outs));
    });
    let (blink, reach) = (animated_value(0.0), animated_value(1.0));
    effect(move || {
        if armed.get().is_some() && !reduce_motion() {
            blink.keyframes([Keyframe::at(0.0, 1.0), Keyframe::at(0.5, opacity::LOW), Keyframe::at(1.0, 1.0)], KeyframeTiming::new(motion::PULSE).easing(motion::STANDARD).infinite());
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
            reach.set(0.0);
            newest.set(Some((o, i)));
            links.set(l);
            armed.set(None);
            cx.emit(PatchBayEvent::Patch(o as u32, i as u32));
            animate(&reach, 1.0, motion::SLOW, motion::OUT);
            return;
        }
        if links.with(|l| l.iter().any(|&(_, k)| k == i)) {
            links.update(|l| l.retain(|&(_, k)| k != i));
            cx.emit(PatchBayEvent::Unpatch(i as u32));
        }
    };
    let name_height = text::CAPTION.line_height + space::S2;
    let between = move || side() * 2.0;
    let cables = canvas(move || {
        let x_of = |i: usize| (i as f32 + 0.5) * pitch();
        let top = (name_height + side() / 2.0).0;
        let bottom = top + (side() + between()).0;
        let bend = (bottom - top) / 2.0;
        links.get().into_iter().fold(Painter::new().line_width(stroke::LINE.0).line_cap(LineCap::Round), |p, (o, i)| {
            let (x0, x1, fresh) = (x_of(o), x_of(i), newest.get() == Some((o, i)));
            let part = |from: f32, to: f32| if fresh { CanvasArg::from(&reach.mul(to - from).add(from)) } else { CanvasArg::from(to) };
            let spot = |x: f32, y: f32| Point::new(part(x0, x), part(top, y));
            p.stroke_color(paint(tint(o))).begin_path().move_to(x0, top).bezier_curve_to(spot(x0, top + bend), spot(x1, bottom - bend), spot(x1, bottom)).stroke()
        })
    })
    .absolute()
    .inset(space::S0)
    .pointer_events(PointerEvents::None);
    let jack = move |i: usize, output: bool| {
        let name = move || if output { out_name(i) } else { in_name(i) };
        let source = move || links.with(|l| l.iter().find(|&&(o, k)| if output { o == i } else { k == i }).map(|&(o, _)| o));
        let waits = move || output && armed.get() == Some(i);
        let plug = move || view().absolute().inset(-stroke::BORDER).items_center().justify_center().rounded(radius::FULL).border(stroke::LINE).border_color(move || source().map_or(AdaptiveColor::TRANSPARENT, tint)).child(view().size(relative(0.4)).rounded(radius::FULL).bg(move || source().map_or(AdaptiveColor::TRANSPARENT, tint)));
        let halo = move || view().absolute().inset(-space::S1).rounded(radius::FULL).border(stroke::LINE).border_color(color::primary).bind_opacity(&blink);
        let port = socket(side).child(dynamic(move || source().is_some().then(plug))).child(dynamic(move || waits().then(halo)));
        let words = typeset(text(name).number_of_lines(1), text::CAPTION).text_color(move || if waits() || source().is_some() { color::foreground() } else { color::muted_foreground() });
        let target = view()
            .role(AccessibilityRole::Button)
            .focusable(true)
            .label(move || match source() {
                Some(o) if !output => fill_or(name(), &word(3), &[("from", &out_name(o)), ("to", &name())]),
                _ => name(),
            })
            .accessibility_state(move || AccessibilityState { selected: waits(), ..AccessibilityState::default() })
            .on_press(move || if output { tap_out(i) } else { tap_in(i) })
            .group()
            .w(move || px(pitch()))
            .items_center()
            .gap(space::S2);
        if output { target.child(words).child(port) } else { target.child(port).child(words) }
    };
    let heading = move |i: usize| typeset(text(move || word(i)).number_of_lines(1), text::LABEL).text_color(color::foreground);
    let field = view()
        .relative()
        .self_start()
        .gap(between)
        .child(cables)
        .child(dynamic(move || view().flex_row().children((0..outs()).map(move |i| jack(i, true))).into_element()))
        .child(dynamic(move || view().flex_row().children((0..ins()).map(move |i| jack(i, false))).into_element()));
    let clear = move || icon_button().glyph(IconGlyph::Trash).label(Prop::bind(move || word(4))).variant(IconButtonVariant::Ghost).size(Size::Small).on_press(move || {
        links.set(Vec::new());
        armed.set(None);
        newest.set(None);
        cx.emit(PatchBayEvent::Clear);
    });
    frame(view(), plain)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w(|| Length::Auto)
        .self_start()
        .max_w(relative(1.0))
        .gap(|| space::S4)
        .child(view().flex_row().justify_between().items_center().gap(space::S4).child(heading(0)).child(named(move || word(4), clear)))
        .child(scroll().horizontal().scrollbar(false).child(field))
        .child(heading(1))
        .child(typeset(text(move || word(2)), text::BODY).text_color(move || if armed.get().is_some() { color::foreground() } else { color::muted_foreground() }))
}
