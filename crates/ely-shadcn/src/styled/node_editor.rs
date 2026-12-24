//! 0266 NodeEditor: steps on a board, wired by dragging a cable from an output to an input.

use std::sync::atomic::{AtomicU32, Ordering};

use nsh_core::{TransformKind, canvas::LineJoin, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::{spring, state_transition},
    styled::{
        button::{ButtonVariant, face},
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        look::{appear, either, named, ringed, says, told},
        text::typeset,
        text_field::caption,
        whiteboard_canvas::{grid, layer},
    },
    tokens::{color, dot, motion, opacity, radius, shadow, size, space, stroke, text},
};

/// The look of a [`NodeEditor`]; `dots` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum NodeEditorVariant {
    /// A grid of dots.
    #[default]
    Dots,
    /// Ruled squares.
    Ruled,
}

/// The props of [`NodeEditor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NodeEditorProps {
    /// The heading above the board.
    pub label: Prop<SharedString>,
    /// The kinds of steps; the board starts with one of each, wired in a chain, and the add button goes through them.
    #[prop(default)]
    pub nodes: Prop<Vec<SharedString>>,
    /// The names of a step's ports, in order: first input, first output, second input, second output.
    #[prop(default)]
    pub ports: Prop<Vec<SharedString>>,
    /// The words, in order: the add button, the delete button, the hint under the board, the zoom button, which only a desktop has.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<NodeEditorVariant>,
}

/// What a [`NodeEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NodeEditorEvent {
    /// A cable was connected: from a step and its output to a step and its input, each port 0 or 1.
    #[args(from, output, to, input)]
    Connect(u32, u32, u32, u32),
    /// The board changed: how many steps and cables it holds.
    #[args(nodes, cables)]
    Change(u32, u32),
}

/// A place on the board in points at full size.
type Spot = (f32, f32);

/// A step: its kind and its place.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Node {
    id: u32,
    kind: usize,
    at: Spot,
}

/// One end of a cable: a step and which of its inputs or outputs.
type Port = (u32, usize);

/// A cable from an output to an input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Wire {
    from: Port,
    to: Port,
}

/// The width of a step.
const WIDTH: f32 = space::S16.0 * 2.25;

/// The gaps between the steps of the first layout, and the room around them.
const GAP: Spot = (space::S8.0, space::S6.0);
const MARGIN: f32 = space::S6.0;

/// The least height of the board.
const HEIGHT: f32 = space::S16.0 * 4.5;

/// How far a cable goes straight out of a port, and the radius of its bends.
const LEAD: f32 = space::S3.0;
const BEND: f32 = space::S2.0;

/// The board used last, which alone hears the keys.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Front(Option<u32>);

/// Each board's id.
static NEXT: AtomicU32 = AtomicU32::new(0);

/// The steps the zoom button goes through.
const ZOOMS: [f32; 3] = [1.0, 0.75, 0.5];

/// The height of a step's title and of each row of ports.
fn row() -> f32 {
    touch_height(space::S8).0
}

/// The height of a step.
fn tall() -> f32 {
    row() * 3.0
}

/// Where port `at` of a step is: its inputs on the left, its outputs on the right.
fn socket_at(n: &Node, output: bool, at: usize) -> Spot {
    (if output { n.at.0 + WIDTH } else { n.at.0 }, n.at.1 + row() * (at as f32 + 1.5))
}

/// The way of a cable from `a` to `b`: across at the middle, or around between the two rows when `b` is behind.
fn route(a: Spot, b: Spot) -> Vec<Spot> {
    if b.0 >= a.0 + LEAD * 2.0 {
        let mid = (a.0 + b.0) / 2.0;
        return vec![a, (mid, a.1), (mid, b.1), b];
    }
    let (out, back, mid) = (a.0 + LEAD, b.0 - LEAD, (a.1 + b.1) / 2.0);
    vec![a, (out, a.1), (out, mid), (back, mid), (back, b.1), b]
}

/// Draws `way` with its corners rounded.
fn trace(g: Painter, way: &[Spot]) -> Painter {
    let at = |p: Spot| point(px(p.0), px(p.1));
    let long = |a: Spot, b: Spot| (a.0 - b.0).hypot(a.1 - b.1);
    let g = way.windows(3).fold(g.begin_path().move_to(way[0].0, way[0].1), |g, w| {
        let bend = BEND.min(long(w[0], w[1]) / 2.0).min(long(w[1], w[2]) / 2.0);
        g.arc_to(at(w[1]), at(w[2]), px(bend))
    });
    let end = way[way.len() - 1];
    g.line_to(end.0, end.1).stroke()
}

/// A press on an output, then on an input, connects them too; Delete removes the chosen step, Escape lets go of it and of a cable.
#[component]
pub fn NodeEditor(props: NodeEditorProps, cx: Scope<NodeEditorEvent>) -> impl IntoElement {
    let ruled = move || props.variant.get() == NodeEditorVariant::Ruled;
    let word = move |at: usize| props.labels.with(|l| l.get(at).filter(|w| says(w)).cloned().unwrap_or_default());
    let (nodes, wires, next_id) = (signal(Vec::<Node>::new()), signal(Vec::<Wire>::new()), stored(0_u32));
    let (area, deep) = (signal((0.0_f32, 0.0_f32)), signal(HEIGHT));
    // Lays the steps out in rows once the width is known; from then on they stay where they are put.
    let laid = stored(false);
    let offered = told(props.nodes);
    let arrange = move |width: f32| {
        if width <= 0.0 || laid.replace(true) {
            return;
        }
        let columns = ((width - MARGIN * 2.0 + GAP.0) / (WIDTH + GAP.0)).floor().max(1.0) as usize;
        let named = offered.get_untracked();
        let kinds = named.len();
        let place = |k: usize| (MARGIN + (k % columns) as f32 * (WIDTH + GAP.0), MARGIN + (k / columns) as f32 * (tall() + GAP.1));
        nodes.set(named.iter().enumerate().map(|(k, &kind)| Node { id: k as u32, kind, at: place(k) }).collect());
        wires.set((1..kinds).map(|k| Wire { from: (k as u32 - 1, 0), to: (k as u32, 0) }).collect());
        next_id.replace(kinds as u32);
        deep.set(HEIGHT.max(place(kinds.saturating_sub(1)).1 + tall() + MARGIN));
    };
    let report = move || cx.emit(NodeEditorEvent::Change(nodes.with_untracked(Vec::len) as u32, wires.with_untracked(Vec::len) as u32));
    let (chosen, armed, pulled) = (signal(None::<u32>), signal(None::<Port>), signal(None::<Spot>));
    let fresh = stored(None::<Wire>);
    let (me, front, whole) = (Front(Some(NEXT.fetch_add(1, Ordering::Relaxed))), global::<Front>(), element_ref());
    let used = move || {
        if front.get_untracked() != me {
            front.set(me);
        }
    };
    whole.on_focus_in(used);
    cleanup(move || {
        if let Some(front) = try_global::<Front>().filter(|f| f.get_untracked() == me) {
            front.set(Front::default());
        }
    });
    let choose = move |id: u32| {
        used();
        chosen.set(Some(id));
    };
    let (zoom, scale) = (signal(0_usize), animated_value(ZOOMS[0]));
    let factor = move || ZOOMS[zoom.get()];
    effect(move || spring(&scale, factor(), motion::GENTLE));
    let find = move |id: u32| nodes.with(|all| all.iter().find(|n| n.id == id).copied());
    let kind = move |id: u32| find(id).map(|n| props.nodes.with(|k| k.get(n.kind).cloned().unwrap_or_default())).map(|name| either(name, || format!("{} {}", props.label.get(), id + 1).into())).unwrap_or_default();
    let ends = move |wire: Wire| Some((socket_at(&find(wire.from.0)?, true, wire.from.1), socket_at(&find(wire.to.0)?, false, wire.to.1)));
    let connect = move |from: Port, to: Port| {
        let wire = Wire { from, to };
        if from.0 == to.0 || wires.with_untracked(|all| all.contains(&wire)) {
            return;
        }
        fresh.replace(Some(wire));
        wires.update(|all| {
            all.retain(|w| w.to != to);
            all.push(wire);
        });
        cx.emit(NodeEditorEvent::Connect(from.0, from.1 as u32, to.0, to.1 as u32));
        report();
    };
    let remove = move || {
        used();
        let Some(id) = chosen.get_untracked() else { return };
        nodes.update(|all| all.retain(|n| n.id != id));
        wires.update(|all| all.retain(|w| w.from.0 != id && w.to.0 != id));
        chosen.set(None);
        if armed.get_untracked().is_some_and(|from| from.0 == id) {
            armed.set(None);
            pulled.set(None);
        }
        report();
    };
    // The room for a step's corner on the board at the zoom it is drawn in.
    let room = move || {
        let ((w, h), k) = (area.get_untracked(), ZOOMS[zoom.get_untracked()]);
        ((w / k - WIDTH).max(0.0), (h / k - tall()).max(0.0))
    };
    let add = move || {
        let kinds = offered.get_untracked();
        let id = next_id.with(|n| {
            *n += 1;
            *n - 1
        });
        let (count, room) = (nodes.with_untracked(Vec::len) as f32, room());
        let at = ((MARGIN + count * GAP.0) % room.0.max(1.0), (MARGIN + count * GAP.1) % room.1.max(1.0));
        nodes.update(|all| all.push(Node { id, kind: kinds[id as usize % kinds.len()], at }));
        choose(id);
        report();
    };
    let release = move || {
        used();
        chosen.set(None);
        armed.set(None);
        pulled.set(None);
    };
    effect(move || {
        if front.get() != me {
            return;
        }
        let (chosen, held) = (chosen.get().is_some(), armed.get().is_some());
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        if chosen {
            on_key_with("delete", keys, move |_| remove());
            on_key_with("backspace", keys, move |_| remove());
        }
        if chosen || held {
            on_key_with("escape", keys, move |_| release());
        }
    });
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let cables = canvas(move || {
        let ((w, h), k) = (area.get(), factor());
        let (w, h) = (w / k, h / k);
        let mut g = Painter::new();
        if ruled() {
            let pitch = dot::PITCH.0 * 3.0;
            g = g.line_width(stroke::BORDER.0).stroke_color(paint(color::border())).begin_path();
            g = grid(w, pitch).fold(g, |g, x| g.move_to(x, 0.0).line_to(x, h));
            g = grid(h, pitch).fold(g, |g, y| g.move_to(0.0, y).line_to(w, y)).stroke();
        } else {
            let pitch = dot::PITCH.0 * 2.0;
            g = g.fill_color(paint(color::muted_foreground().opacity(opacity::DISABLED))).begin_path();
            g = grid(h, pitch).fold(g, |g, y| grid(w, pitch).fold(g, |g, x| g.rect(bounds(point(px(x), px(y)), nsh_core::Size::new(stroke::BORDER, stroke::BORDER))))).fill();
        }
        g = g.line_width(stroke::LINE.0).line_join(LineJoin::Round);
        for wire in wires.get() {
            let Some((a, b)) = ends(wire) else { continue };
            let lit = chosen.get().is_some_and(|id| id == wire.from.0 || id == wire.to.0);
            g = trace(g.stroke_color(paint(if lit { color::primary() } else { color::muted_foreground().opacity(opacity::DISABLED) })), &route(a, b));
        }
        match (armed.get().and_then(|(id, at)| find(id).map(|n| socket_at(&n, true, at))), pulled.get()) {
            (Some(a), Some(b)) => trace(g.stroke_color(paint(color::primary())).line_dash(&[space::S1_5, space::S1]), &route(a, b)),
            _ => g,
        }
    })
    .absolute()
    .inset(space::S0)
    .pointer_events(PointerEvents::None);
    // A dot runs a new cable once, from its output to its input.
    let pulse = move |wire: ReadSignal<Wire>, _: ReadSignal<usize>| {
        let wire = wire.get_untracked();
        let (Some((a, b)), true) = (untracked(|| ends(wire)), fresh.with(|f| *f == Some(wire)) && !reduce_motion()) else { return view().into_element() };
        fresh.replace(None);
        let (way, half) = (route(a, b), space::S1.0);
        let (x, y, seen) = (animated_value(a.0 - half), animated_value(a.1 - half), animated_value(1.0));
        let total: f32 = way.windows(2).map(|w| (w[0].0 - w[1].0).abs() + (w[0].1 - w[1].1).abs()).sum::<f32>().max(1.0);
        let mut gone = 0.0;
        let stops: Vec<(f32, Spot)> = way.iter().enumerate().map(|(i, p)| {
            gone += if i > 0 { (p.0 - way[i - 1].0).abs() + (p.1 - way[i - 1].1).abs() } else { 0.0 };
            (gone / total, *p)
        }).collect();
        let timing = KeyframeTiming::new(motion::EMPHASIS).easing(motion::LINEAR);
        x.keyframes(stops.iter().map(|(t, p)| Keyframe::at(*t, p.0 - half)), timing.clone());
        y.keyframes(stops.iter().map(|(t, p)| Keyframe::at(*t, p.1 - half)), timing.clone());
        seen.keyframes([Keyframe::new(1.0), Keyframe::at(0.9, 1.0), Keyframe::new(0.0)], timing);
        view().absolute().top(space::S0).left(space::S0).size(space::S2).rounded(radius::FULL).bg(color::primary).bind_opacity(&seen).bind_transform(TransformKind::TranslateX, &x).bind_transform(TransformKind::TranslateY, &y).into_element()
    };
    let socket = move |id: u32, output: bool, at: usize| {
        let name = move || props.ports.with(|p| p.get(at * 2 + usize::from(output)).filter(|w| says(w)).cloned().unwrap_or_default());
        let hot = move || if output { armed.get() == Some((id, at)) } else { armed.get().is_some_and(|a| a.0 != id) };
        let wired = move || wires.with(|all| all.iter().any(|w| if output { w.from == (id, at) } else { w.to == (id, at) }));
        let nearest = move |end: Spot| {
            let inputs = nodes.with_untracked(|all| all.iter().flat_map(|n| [0, 1].map(|at| ((n.id, at), socket_at(n, false, at)))).collect::<Vec<_>>());
            inputs.into_iter().map(|(port, p)| (port, (p.0 - end.0).hypot(p.1 - end.1))).filter(|c| c.1 < row()).min_by(|a, b| a.1.total_cmp(&b.1)).map(|c| c.0)
        };
        let half = space::S2_5 / 2.0;
        let plug = view()
            .absolute()
            .top(px(row() / 2.0) - half)
            .size(space::S2_5)
            .rounded(radius::FULL)
            .border(stroke::LINE)
            .border_color(move || if hot() || wired() { color::primary() } else { color::muted_foreground() })
            .bg(move || if hot() { color::primary() } else { color::card() })
            .group_focus_visible(ringed);
        state_transition(view())
            .group()
            .relative()
            .flex_row()
            .items_center()
            .h(px(row()))
            .min_w(touch_min())
            .px(space::S3)
            .when(output, |v| v.justify_end())
            .accessible(true)
            .role(AccessibilityRole::Button)
            .label(move || SharedString::from(format!("{} {}", kind(id), name()).trim_end().to_string()))
            .focusable(true)
            .text_color(move || if hot() { color::card_foreground() } else { color::muted_foreground() })
            .hover(|s| s.text_color(color::card_foreground))
            .on_press(move || {
                used();
                if output {
                    armed.set(Some((id, at)));
                } else if let Some(from) = armed.get_untracked() {
                    connect(from, (id, at));
                    armed.set(None);
                }
            })
            .claim_touches(TouchClaim::on_move())
            .on_responder_grant(move |_: &ResponderEvent| {
                used();
                if output {
                    armed.set(Some((id, at)));
                }
            })
            .on_responder_move(move |e: &ResponderEvent| {
                let Some(from) = armed.get_untracked().filter(|_| output).and_then(|_| untracked(|| find(id))) else { return };
                let ((x, y), k) = (socket_at(&from, true, at), ZOOMS[zoom.get_untracked()]);
                pulled.set(Some((x + e.gesture.delta.x.0 / k, y + e.gesture.delta.y.0 / k)));
            })
            .on_responder_release(move |_: &ResponderEvent| {
                let (Some(end), Some(from)) = (pulled.get_untracked(), armed.get_untracked()) else { return };
                pulled.set(None);
                armed.set(None);
                if let Some(to) = nearest(end) {
                    connect(from, to);
                }
            })
            .on_responder_terminate(move |_: &ResponderEvent| {
                pulled.set(None);
                armed.set(None);
            })
            .child(if output { plug.right(-half) } else { plug.left(-half) })
            .child(named(name, move || typeset(text(name).number_of_lines(1), text::CAPTION)))
    };
    let module = move |id: ReadSignal<u32>, _: ReadSignal<usize>| {
        let id = id.get_untracked();
        let start = signal((0.0_f32, 0.0_f32));
        let lit = move || chosen.get() == Some(id);
        let at = move || find(id).map(|n| n.at).unwrap_or_default();
        let title = view()
            .group()
            .justify_center()
            .h(px(row()))
            .px(space::S3)
            .rounded_t(radius::LG)
            .border_b(stroke::BORDER)
            .border_color(color::border)
            .bg(move || if lit() { color::accent() } else { AdaptiveColor::TRANSPARENT })
            .accessible(true)
            .role(AccessibilityRole::Button)
            .label(move || kind(id))
            .accessibility_state(move || AccessibilityState { selected: lit(), ..AccessibilityState::default() })
            .focusable(true)
            .on_focus(move || choose(id))
            .on_press(move || choose(id))
            .claim_touches(TouchClaim::on_start())
            .keep_touches(true)
            .on_responder_grant(move |_: &ResponderEvent| {
                choose(id);
                start.set(untracked(at));
            })
            .on_responder_move(move |e: &ResponderEvent| {
                let ((x, y), (right, bottom), k) = (start.get_untracked(), room(), ZOOMS[zoom.get_untracked()]);
                let to = ((x + e.gesture.delta.x.0 / k).clamp(0.0, right), (y + e.gesture.delta.y.0 / k).clamp(0.0, bottom));
                nodes.update(|all| all.iter_mut().filter(|n| n.id == id).for_each(|n| n.at = to));
            })
            .child(typeset(text(move || kind(id)).number_of_lines(1), text::LABEL));
        let side = move |output: bool| view().flex_1().child(socket(id, output, 0)).child(socket(id, output, 1));
        view().absolute().left(move || px(at().0)).top(move || px(at().1)).child(
            appear(view()).child(
                state_transition(view())
                    .w(px(WIDTH))
                    .h(px(tall()))
                    .rounded(radius::LG)
                    .border(stroke::BORDER)
                    .border_color(move || if lit() { color::primary() } else { color::border() })
                    .bg(color::card)
                    .text_color(color::card_foreground)
                    .shadow(shadow::SM)
                    .child(title)
                    .child(view().flex_row().child(side(false)).child(side(true))),
            ),
        )
    };
    let percent = move || format!("{:.0}%", factor() * 100.0);
    // Drawn smaller, the ports are too small for a finger.
    let magnifier = move || face(nsh_base::button(), || ButtonVariant::Ghost)
        .accessibility_label(move || Some(SharedString::from(format!("{} {}", word(3), percent()).trim_start().to_string())))
        .on_press(move || {
            used();
            zoom.update(|z| *z = (*z + 1) % ZOOMS.len());
        })
        .h(touch_height(size::CONTROL_SMALL))
        .min_w(touch_min())
        .items_center()
        .justify_center()
        .px(space::S2_5)
        .child(typeset(text(percent), text::CAPTION).tabular_nums());
    let action = move |glyph: IconGlyph, name: usize, variant: IconButtonVariant| icon_button().glyph(glyph).label(move || word(name)).variant(variant).size(Size::Small);
    let head = view()
        .flex_row()
        .items_center()
        .gap(if is_desktop() { space::S1 } else { space::S3 })
        .child(caption(text(props.label).number_of_lines(1)).flex_1())
        .child(when(is_desktop, magnifier))
        .child(named(move || word(1), move || action(IconGlyph::Trash, 1, IconButtonVariant::Ghost).disabled(move || chosen.get().is_none()).on_press(remove)))
        .child(named(move || word(0), move || action(IconGlyph::Plus, 0, IconButtonVariant::Outline).disabled(move || offered.with(Vec::is_empty)).on_press(add)));
    let board = view()
        .relative()
        .w_full()
        .h(move || px(deep.get()))
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(color::background)
        .overflow_hidden()
        .on_layout(move |b: &Bounds<Points>| {
            arrange(b.size.width.0);
            area.set((b.size.width.0, b.size.height.0));
        })
        // Lets go of the step and the cable, as Escape does; neither a Tab stop nor an element screen readers meet, so its steps are read on their own.
        .focusable(false)
        .accessible(false)
        .on_press(release)
        .child(
            layer(area, factor)
                .bind_transform(TransformKind::Scale, &scale)
                .child(cables)
                .child(view().absolute().inset(space::S0).pointer_events(PointerEvents::None).child(each(move || wires.get(), |w: &Wire| (w.from, w.to), pulse)))
                .child(view().absolute().inset(space::S0).pointer_events(PointerEvents::BoxNone).child(each(move || nodes.with(|all| all.iter().map(|n| n.id).collect::<Vec<_>>()), |id: &u32| *id, module))),
        );
    let hint = dynamic(move || (!word(2).is_empty()).then(|| typeset(text(move || word(2)), text::BODY).text_color(color::muted_foreground)));
    view().element_ref(&whole).w_full().gap(space::S2).child(head).child(board).child(hint)
}
