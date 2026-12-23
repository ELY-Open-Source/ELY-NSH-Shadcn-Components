//! 0266 NodeEditor: modules on a board patched output to input with right-angle cables; signal dots run along the cables (reference image 4 schematic lines, image 6 dot grid).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    IconButtonVariant, IconGlyph, Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{icon_button::icon_button, text::typeset, text_field::caption},
    tokens::{color, dot, motion, space, stroke, text},
};

/// The look of a [`NodeEditor`]; `board` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum NodeEditorVariant {
    /// Bone board with a dot grid.
    #[default]
    Board,
    /// Ink board with light cables, a blueprint.
    Blueprint,
}

/// The props of [`NodeEditor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NodeEditorProps {
    /// What screen readers call the board.
    pub label: Prop<SharedString>,
    /// The module kinds; the board starts with one of each patched in a chain, and the add key cycles through them.
    #[prop(default)]
    pub nodes: Prop<Vec<SharedString>>,
    /// The port names, in the order input, output, control input, gate output.
    #[prop(default)]
    pub ports: Prop<Vec<SharedString>>,
    /// The words: add, delete, the patching hint, zoom.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<NodeEditorVariant>,
}

/// What a [`NodeEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NodeEditorEvent {
    /// A cable was patched: from module, its output (0 out, 1 gate), to module, its input (0 in, 1 control).
    #[args(from, output, to, input)]
    Connect(u32, u32, u32, u32),
    /// The patch changed: how many modules and cables it has.
    #[args(nodes, cables)]
    Change(u32, u32),
}

/// A module: its kind and place on the board.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Node {
    id: u32,
    kind: usize,
    x: f32,
    y: f32,
}

/// A cable: module and output to module and input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Wire {
    from: u32,
    output: usize,
    to: u32,
    input: usize,
}

/// Module width.
const WIDTH: f32 = space::S9.0 * 2.0;
/// Module header height and port row height.
const ROW: f32 = space::S6.0;
/// The zoom steps.
const ZOOMS: [f32; 3] = [1.0, 0.75, 0.5];

/// Where port `row` of a module at `n` sits: left for inputs, right for outputs.
fn port(n: &Node, output: bool, row: usize) -> (f32, f32) {
    (if output { n.x + WIDTH } else { n.x }, n.y + ROW + ROW * row as f32 + ROW / 2.0)
}

/// The right-angle route from `a` to `b`: out, across at the middle, in.
fn route(a: (f32, f32), b: (f32, f32)) -> [(f32, f32); 4] {
    let mid = if b.0 > a.0 + ROW { (a.0 + b.0) / 2.0 } else { a.0 + ROW / 2.0 };
    [a, (mid, a.1), (mid, b.1), b]
}

/// A patch board: a module pops in where it is added, the dragged cable follows the finger in vermilion and lands on the nearest input, and a dot runs each cable from output to input.
#[component]
pub fn NodeEditor(props: NodeEditorProps, cx: Scope<NodeEditorEvent>) -> impl IntoElement {
    let blueprint = move || props.variant.get() == NodeEditorVariant::Blueprint;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let port_name = move |at: usize| props.ports.with(|p| p.get(at).cloned().unwrap_or_default());
    let ink = move || if blueprint() { color::inverse_foreground() } else { color::foreground() };
    let width = signal(0.0_f32);
    let (nodes, wires) = (signal(Vec::<Node>::new()), signal(Vec::<Wire>::new()));
    let next_id = signal(0u32);
    let laid = signal(false);
    effect(move || {
        let w = width.get();
        if w <= 0.0 || laid.get_untracked() {
            return;
        }
        laid.set(true);
        let columns = ((w - space::S4.0) / (WIDTH + space::S6.0)).floor().max(1.0) as usize;
        let kinds = props.nodes.with_untracked(Vec::len);
        nodes.set((0..kinds).map(|k| Node { id: k as u32, kind: k, x: space::S4.0 + (k % columns) as f32 * (WIDTH + space::S6.0), y: space::S4.0 + (k / columns) as f32 * (ROW * 3.0 + space::S5.0) }).collect());
        wires.set((1..kinds).map(|k| Wire { from: k as u32 - 1, output: 0, to: k as u32, input: 0 }).collect());
        next_id.set(kinds as u32);
    });
    let report = move || cx.emit(NodeEditorEvent::Change(nodes.with_untracked(Vec::len) as u32, wires.with_untracked(Vec::len) as u32));
    let (chosen, armed, drag) = (signal(None::<u32>), signal(None::<(u32, usize)>), signal(None::<(f32, f32)>));
    let zoom = signal(0usize);
    let scale = animated_value(1.0);
    effect(move || animate(&scale, ZOOMS[zoom.get()], motion::BASE, motion::OUT));
    let find = move |id: u32| nodes.with(|all| all.iter().find(|n| n.id == id).copied());
    let connect = move |from: (u32, usize), to: (u32, usize)| {
        if from.0 == to.0 {
            return;
        }
        let wire = Wire { from: from.0, output: from.1, to: to.0, input: to.1 };
        wires.update(|all| {
            all.retain(|w| !(w.to == wire.to && w.input == wire.input));
            all.push(wire);
        });
        cx.emit(NodeEditorEvent::Connect(from.0, from.1 as u32, to.0, to.1 as u32));
        report();
    };
    let remove = move || {
        let Some(id) = chosen.get_untracked() else { return };
        nodes.update(|all| all.retain(|n| n.id != id));
        wires.update(|all| all.retain(|w| w.from != id && w.to != id));
        chosen.set(None);
        report();
    };
    let add = move || {
        let kinds = props.nodes.with_untracked(Vec::len).max(1);
        let id = next_id.get_untracked();
        next_id.set(id + 1);
        let count = nodes.with_untracked(Vec::len) as f32;
        nodes.update(|all| all.push(Node { id, kind: id as usize % kinds, x: space::S4.0 + (count * space::S5.0) % (width.get_untracked() - WIDTH).max(1.0), y: space::S4.0 + count * space::S3.0 }));
        chosen.set(Some(id));
        report();
    };
    effect(move || {
        if chosen.get().is_none() {
            return;
        }
        for key in ["delete", "backspace"] {
            on_key_with(key, KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| remove());
        }
    });
    let release = move || {
        chosen.set(None);
        armed.set(None);
        drag.set(None);
    };
    effect(move || {
        if chosen.get().is_some() || armed.get().is_some() {
            on_key_with("escape", KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| release());
        }
    });
    let cables = canvas(move || {
        let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
        let mut g = Painter::new();
        let (w, h) = (width.get(), space::S9.0 * 6.0);
        g = g.fill_color(paint(if blueprint() { color::inverse_line() } else { color::border() }));
        let mut y = dot::PITCH.0 * 2.0;
        while y < h {
            let mut x = dot::PITCH.0 * 2.0;
            while x < w {
                g = g.fill_rect(x, y, stroke::HAIRLINE.0, stroke::HAIRLINE.0);
                x += dot::PITCH.0 * 2.0;
            }
            y += dot::PITCH.0 * 2.0;
        }
        g = g.line_width(stroke::BORDER.0).stroke_color(paint(ink()));
        for wire in wires.get() {
            let (Some(a), Some(b)) = (find(wire.from), find(wire.to)) else { continue };
            let lit = chosen.get().is_some_and(|c| c == wire.from || c == wire.to);
            let pts = route(port(&a, true, wire.output), port(&b, false, wire.input));
            g = g.stroke_color(paint(if lit { color::accent() } else { ink() })).begin_path().move_to(pts[0].0, pts[0].1);
            for p in &pts[1..] {
                g = g.line_to(p.0, p.1);
            }
            g = g.stroke();
        }
        if let (Some((id, output)), Some(to)) = (armed.get(), drag.get()) {
            if let Some(a) = find(id) {
                let pts = route(port(&a, true, output), to);
                g = g.stroke_color(paint(color::accent())).line_dash(&[space::S1, space::S1]).begin_path().move_to(pts[0].0, pts[0].1);
                for p in &pts[1..] {
                    g = g.line_to(p.0, p.1);
                }
                g = g.stroke().line_dash(&[]);
            }
        }
        g
    })
    .absolute()
    .inset(space::S0)
    .pointer_events(PointerEvents::None);
    let pulse = move |wire: Wire| {
        let (tx, ty) = (animated_value(0.0), animated_value(0.0));
        effect(move || {
            let (Some(a), Some(b)) = (find(wire.from), find(wire.to)) else { return };
            let pts = route(port(&a, true, wire.output), port(&b, false, wire.input));
            let half = space::S1.0;
            if reduce_motion() {
                return;
            }
            let timing = KeyframeTiming::new(motion::PULSE * 2.0).easing(motion::LINEAR).infinite();
            tx.keyframes(pts.map(|p| Keyframe::new(p.0 - half)), timing.clone());
            ty.keyframes(pts.map(|p| Keyframe::new(p.1 - half)), timing);
        });
        view().absolute().top(space::S0).left(space::S0).size(space::S2).bg(color::accent).pointer_events(PointerEvents::None).bind_transform(TransformKind::TranslateX, &tx).bind_transform(TransformKind::TranslateY, &ty)
    };
    let socket = move |id: u32, output: bool, row: usize| {
        let name = move || port_name(if output { row * 2 + 1 } else { row * 2 });
        let hot = move || if output { armed.get() == Some((id, row)) } else { armed.get().is_some_and(|a| a.0 != id) };
        let origin = signal((0.0_f32, 0.0_f32));
        state_transition(
            view()
                .flex_row()
                .items_center()
                .gap(space::S1)
                .h(px(ROW))
                .style_when(move || output, |s| s.flex_row_reverse())
                .accessible(true)
                .role(AccessibilityRole::Button)
                .label(move || SharedString::from(format!("{} {}", find(id).map(|n| props.nodes.with(|k| k.get(n.kind).cloned().unwrap_or_default())).unwrap_or_default(), name())))
                .focusable(true)
                .on_press(move || {
                    if output {
                        armed.set(Some((id, row)));
                    } else if let Some(from) = armed.get_untracked() {
                        connect(from, (id, row));
                        armed.set(None);
                    }
                })
                .claim_touches(TouchClaim::on_move())
                .on_responder_grant(move |_: &ResponderEvent| {
                    if output {
                        armed.set(Some((id, row)));
                        origin.set(find(id).map(|n| port(&n, true, row)).unwrap_or_default());
                    }
                })
                .on_responder_move(move |e: &ResponderEvent| {
                    if output && armed.get_untracked().is_some() {
                        let (x, y) = origin.get_untracked();
                        drag.set(Some((x + e.gesture.delta.x.0, y + e.gesture.delta.y.0)));
                    }
                })
                .on_responder_release(move |_: &ResponderEvent| {
                    let (Some(end), Some(from)) = (drag.get_untracked(), armed.get_untracked()) else { return };
                    drag.set(None);
                    armed.set(None);
                    let near = nodes.with_untracked(|all| {
                        all.iter()
                            .flat_map(|n| (0..2).map(move |r| (n.id, r, port(n, false, r))))
                            .map(|(nid, r, p)| (nid, r, (p.0 - end.0).hypot(p.1 - end.1)))
                            .filter(|c| c.2 < ROW)
                            .min_by(|a, b| a.2.total_cmp(&b.2))
                    });
                    if let Some((to, r, _)) = near {
                        connect(from, (to, r));
                    }
                })
                .on_responder_terminate(move |_: &ResponderEvent| {
                    drag.set(None);
                    armed.set(None);
                })
                .child(view().size(space::S3).ml(if output { space::S0 } else { -space::S2 }).mr(if output { -space::S2 } else { space::S0 }).border(stroke::BORDER).border_color(ink).bg(move || if hot() { color::accent() } else if blueprint() { color::inverse() } else { color::card() }))
                .child(typeset(text(name), text::MICRO).text_color(move || if blueprint() { color::inverse_line() } else { color::muted_foreground() })),
        )
    };
    let module = move |id: u32| {
        let pop = animated_value(if reduce_motion() { 1.0 } else { 0.6 });
        animate(&pop, 1.0, motion::BASE, motion::OUT);
        let start = signal((0.0_f32, 0.0_f32));
        let lit = move || chosen.get() == Some(id);
        let kind = move || find(id).map(|n| props.nodes.with(|k| k.get(n.kind).cloned().unwrap_or_default())).unwrap_or_default();
        view()
            .absolute()
            .left(move || px(find(id).map_or(0.0, |n| n.x)))
            .top(move || px(find(id).map_or(0.0, |n| n.y)))
            .w(px(WIDTH))
            .border(stroke::BORDER)
            .border_color(move || if lit() { color::accent() } else { ink() })
            .bg(move || if blueprint() { color::inverse() } else { color::card() })
            .bind_transform(TransformKind::Scale, &pop)
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .h(px(ROW))
                    .px(space::S2)
                    .bg(move || if lit() { color::accent() } else { ink() })
                    .accessible(true)
                    .role(AccessibilityRole::Button)
                    .label(kind)
                    .focusable(true)
                    .on_focus(move || chosen.set(Some(id)))
                    .on_press(move || chosen.set(Some(id)))
                    .claim_touches(TouchClaim::on_start())
                    .keep_touches(true)
                    .on_responder_grant(move |_: &ResponderEvent| {
                        chosen.set(Some(id));
                        start.set(find(id).map(|n| (n.x, n.y)).unwrap_or_default());
                    })
                    .on_responder_move(move |e: &ResponderEvent| {
                        let (x0, y0) = start.get_untracked();
                        let k = ZOOMS[zoom.get_untracked()];
                        let (x, y) = ((x0 + e.gesture.delta.x.0 / k).clamp(0.0, (width.get_untracked() / k - WIDTH).max(0.0)), (y0 + e.gesture.delta.y.0 / k).clamp(0.0, space::S9.0 * 6.0 / k - ROW * 3.0));
                        nodes.update(|all| {
                            if let Some(n) = all.iter_mut().find(|n| n.id == id) {
                                n.x = x;
                                n.y = y;
                            }
                        });
                    })
                    .child(typeset(text(kind), text::LABEL).text_color(move || if blueprint() && !lit() { color::inverse() } else { color::inverse_foreground() }))
                    .child(typeset(text(format!("{:02}", id + 1)), text::MICRO).text_color(move || if lit() { color::inverse_foreground() } else { color::inverse_line() })),
            )
            .child(view().flex_row().justify_between().child(view().child(socket(id, false, 0)).child(socket(id, false, 1))).child(view().child(socket(id, true, 0)).child(socket(id, true, 1))))
    };
    let tools = view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(space::S1)
        .child(caption(text(props.label).number_of_lines(1)).flex_1())
        .child(typeset(text(move || format!("{:.0}%", ZOOMS[zoom.get()] * 100.0)), text::LABEL).text_color(color::muted_foreground))
        .child(icon_button().glyph(IconGlyph::Grid).label(move || word(3)).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || zoom.update(|z| *z = (*z + 1) % ZOOMS.len())))
        .child(icon_button().glyph(IconGlyph::Trash).label(move || word(1)).variant(IconButtonVariant::Quiet).size(Size::Small).disabled(Prop::bind(move || chosen.get().is_none())).on_press(remove))
        .child(icon_button().glyph(IconGlyph::Plus).label(move || word(0)).variant(IconButtonVariant::Outline).size(Size::Small).on_press(add));
    view()
        .w_full()
        .gap(space::S2)
        .child(tools)
        .child(
            view()
                .relative()
                .w_full()
                .h(space::S9 * 6.0)
                .min_h(touch_height(space::S9))
                .border(stroke::BORDER)
                .border_color(color::foreground)
                .bg(move || if blueprint() { color::inverse() } else { color::card() })
                .overflow_hidden()
                .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
                // Lets go of the module and the cable, as Escape does; neither a Tab stop nor an element screen readers meet, so its modules are read on their own.
                .focusable(false)
                .accessible(false)
                .on_press(release)
                .child(
                    view()
                        .absolute()
                        .inset(space::S0)
                        .origin_top_left()
                        .bind_transform(TransformKind::Scale, &scale)
                        .child(cables)
                        .child(view().absolute().inset(space::S0).pointer_events(PointerEvents::None).child(each(move || wires.get(), |w: &Wire| (w.from, w.output, w.to, w.input), move |w: ReadSignal<Wire>, _: ReadSignal<usize>| pulse(w.get_untracked()))))
                        .child(view().absolute().inset(space::S0).pointer_events(PointerEvents::BoxNone).child(each(move || nodes.with(|all| all.iter().map(|n| n.id).collect::<Vec<_>>()), |id: &u32| *id, move |id: ReadSignal<u32>, _: ReadSignal<usize>| module(id.get_untracked())))),
                ),
        )
        .child(typeset(text(move || word(2)), text::BODY).text_color(move || if armed.get().is_some() { color::accent() } else { color::muted_foreground() }))
}
