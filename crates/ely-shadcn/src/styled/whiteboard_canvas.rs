//! 0265 WhiteboardCanvas: a board to sketch on with a pen, lines, boxes, ellipses and notes, its tools floating over it.

use nsh_core::{
    TransformKind,
    canvas::{LineCap, LineJoin},
    keymap::When,
    prelude::*,
};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::spring,
    styled::{
        button::{ButtonVariant, face},
        icon::{IconGlyph, icon},
        icon_button::{IconButtonVariant, icon_button},
        look::{appear, named, ringed, says},
        rich_text_editor::tool,
        text::typeset,
        text_field::caption,
    },
    tokens::{color, dot, motion, opacity, radius, shadow, size, space, stroke, text},
};

/// The look of a [`WhiteboardCanvas`]; `dots` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum WhiteboardCanvasVariant {
    /// A grid of dots.
    #[default]
    Dots,
    /// Ruled squares.
    Ruled,
}

/// The props of [`WhiteboardCanvas`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WhiteboardCanvasProps {
    /// The heading above the board; screen readers name the board and its tools by it.
    pub label: Prop<SharedString>,
    /// What screen readers call the seven tools: select, pen, line, rectangle, ellipse, note, eraser.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// What screen readers call the other buttons, in order: undo, redo, clear, zoom.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The shapes on the board at first, each its tool (1 pen, 2 line, 3 rectangle, 4 ellipse) and then its points as x, y pairs.
    #[prop(default)]
    pub shapes: Prop<Vec<Vec<f64>>>,
    /// The words of a note on the board at first; empty puts none there.
    #[prop(default)]
    pub note: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<WhiteboardCanvasVariant>,
    /// The height of the board: 320, 224 or 448 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`WhiteboardCanvas`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WhiteboardCanvasEvent {
    /// The drawing changed: how many shapes and notes it holds.
    #[args(shapes)]
    Change(u32),
}

/// A tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tool {
    Select,
    Pen,
    Line,
    Rect,
    Ellipse,
    Note,
    Eraser,
}

/// The tools in order, each with its glyph and its key.
const TOOLS: [(Tool, IconGlyph, &str); 7] = [
    (Tool::Select, IconGlyph::Pointer, "v"),
    (Tool::Pen, IconGlyph::Pen, "p"),
    (Tool::Line, IconGlyph::Line, "l"),
    (Tool::Rect, IconGlyph::Rect, "r"),
    (Tool::Ellipse, IconGlyph::Ellipse, "o"),
    (Tool::Note, IconGlyph::Type, "t"),
    (Tool::Eraser, IconGlyph::Eraser, "e"),
];

/// A place on the board in points at full size.
type Spot = (f32, f32);

/// A drawn shape or a note.
#[derive(Debug, Clone, PartialEq)]
struct Shape {
    id: u32,
    tool: Tool,
    points: Vec<Spot>,
    note: String,
}

/// How far `p` is from the line between `a` and `b`.
fn distance(p: Spot, a: Spot, b: Spot) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx * dx + dy * dy;
    let t = if length > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length).clamp(0.0, 1.0) } else { 0.0 };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

impl Shape {
    /// Its first and last points.
    fn ends(&self) -> (Spot, Spot) {
        let first = self.points.first().copied().unwrap_or_default();
        (first, self.points.last().copied().unwrap_or(first))
    }

    /// Whether a press at `p` is on it.
    fn hit(&self, p: Spot) -> bool {
        let (a, b) = self.ends();
        let within = |b: Spot| (a.0.min(b.0) - REACH..=a.0.max(b.0) + REACH).contains(&p.0) && (a.1.min(b.1) - REACH..=a.1.max(b.1) + REACH).contains(&p.1);
        match self.tool {
            Tool::Note => within((a.0 + NOTE.0, a.1 + NOTE.1)),
            Tool::Rect | Tool::Ellipse => within(b),
            _ => self.points.windows(2).any(|w| distance(p, w[0], w[1]) < REACH),
        }
    }
}

/// The shape `numbers` stand for: its tool's place in [`TOOLS`], then its points; none when they stand for no drawn shape.
fn shape(id: u32, numbers: &[f64]) -> Option<Shape> {
    let (kind, pairs) = numbers.split_first()?;
    let tool = TOOLS.get(*kind as usize).map(|t| t.0).filter(|t| !matches!(t, Tool::Select | Tool::Note | Tool::Eraser))?;
    let points: Vec<Spot> = pairs.chunks_exact(2).map(|p| (p[0] as f32, p[1] as f32)).filter(|p| p.0.abs() <= FARTHEST && p.1.abs() <= FARTHEST).collect();
    (points.len() > 1).then_some(Shape { id, tool, points, note: String::new() })
}

/// How far from the corner of the board a point can be; what is farther, or no number, is left out.
const FARTHEST: f32 = 1e6;

/// How far from a shape a press still takes it.
const REACH: f32 = space::S3.0;

/// The width of a note and its least height.
const NOTE: (f32, f32) = (space::S16.0 * 2.5, space::S16.0);

/// The changes kept to undo.
const HISTORY: usize = 50;

/// The steps the zoom button goes through.
pub(crate) const ZOOMS: [f32; 3] = [1.0, 1.5, 0.75];

/// The most grid lines along a side.
const LINES: usize = 256;

/// The places of the grid along `length`, `pitch` apart; however long the side, they end.
pub(crate) fn grid(length: f32, pitch: f32) -> impl Iterator<Item = f32> {
    (1..=((length / pitch) as usize).min(LINES)).map(move |k| k as f32 * pitch)
}

/// The layer of a board of `area` that covers it once drawn at the scale `zoom`.
pub(crate) fn layer(area: Signal<(f32, f32)>, zoom: impl Fn() -> f32 + Copy + 'static) -> View {
    view().absolute().top(space::S0).left(space::S0).w(move || px(area.get().0 / zoom())).h(move || px(area.get().1 / zoom())).origin_top_left()
}

/// The height of the board at `size`.
fn height(size: Size) -> Points {
    match size {
        Size::Small => space::S16 * 3.5,
        Size::Default => space::S16 * 5.0,
        Size::Large => space::S16 * 7.0,
    }
}

/// A raised bar over a board.
fn raised() -> View {
    view().max_w(relative(1.0)).rounded(radius::LG).border(stroke::BORDER).border_color(color::border).bg(color::popover).shadow(shadow::MD).overflow_hidden()
}

/// With the focus on the board, V, P, L, R, O, T and E take a tool, Cmd or Ctrl with Z undoes and with Shift redoes.
#[component]
pub fn WhiteboardCanvas(props: WhiteboardCanvasProps, cx: Scope<WhiteboardCanvasEvent>) -> impl IntoElement {
    let ruled = move || props.variant.get() == WhiteboardCanvasVariant::Ruled;
    let word = move |at: usize| props.labels.with(|l| l.get(at).filter(|w| says(w)).cloned().unwrap_or_default());
    let first = props.note.get_untracked().to_string();
    let margin = space::S4.0;
    let mut start: Vec<Shape> = props.shapes.with_untracked(|all| all.iter().enumerate().filter_map(|(i, numbers)| shape(i as u32 + 1, numbers)).collect());
    let next_id = stored(props.shapes.with_untracked(Vec::len) as u32 + 1);
    if says(&first) {
        start.push(Shape { id: 0, tool: Tool::Note, points: vec![(margin, margin + space::S10.0)], note: first });
    }
    let shapes = signal(start);
    let (past, future, before) = (signal(Vec::<Vec<Shape>>::new()), signal(Vec::<Vec<Shape>>::new()), stored(None::<Vec<Shape>>));
    let (chosen, live, moving) = (signal(1_usize), signal(None::<u32>), signal((0.0_f32, 0.0_f32)));
    let current = move || TOOLS[chosen.get()].0;
    // The tool a drag began with, which it keeps though a key takes another.
    let held = stored(Tool::Select);
    let (zoom, scale, area) = (signal(0_usize), animated_value(ZOOMS[0]), signal((0.0_f32, 0.0_f32)));
    effect(move || spring(&scale, ZOOMS[zoom.get()], motion::GENTLE));
    let report = move || cx.emit(WhiteboardCanvasEvent::Change(shapes.with_untracked(Vec::len) as u32));
    let begin = move || _ = before.replace(Some(shapes.get_untracked()));
    // Keeps what the board was, if it changed since `begin`.
    let finish = move || {
        live.set(None);
        let Some(was) = before.replace(None) else { return };
        if shapes.with_untracked(|now| *now != was) {
            past.update(|p| {
                p.push(was);
                let over = p.len().saturating_sub(HISTORY);
                p.drain(..over);
            });
            future.set(vec![]);
            report();
        }
    };
    let travel = move |from: Signal<Vec<Vec<Shape>>>, to: Signal<Vec<Vec<Shape>>>| {
        let Some(next) = from.with_untracked(|f| f.last().cloned()) else { return };
        from.update(|f| _ = f.pop());
        to.update(|t| t.push(shapes.get_untracked()));
        shapes.set(next);
        report();
    };
    let (undo, redo) = (move || travel(past, future), move || travel(future, past));
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, for_focus: true, ..KeyOptions::default() };
        on_key_with("mod+z", keys, move |_| undo());
        on_key_with("mod+shift+z", keys, move |_| redo());
        for (n, (_, _, key)) in TOOLS.iter().enumerate() {
            on_key_with(key, keys, move |_| chosen.set(n));
        }
    });
    let local = move |p: Point<Points>| {
        let k = ZOOMS[zoom.get_untracked()];
        (p.x.0 / k, p.y.0 / k)
    };
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let drawing = canvas(move || {
        let ((w, h), k) = (area.get(), ZOOMS[zoom.get()]);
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
        g = g.line_width(stroke::LINE.0).line_cap(LineCap::Round).line_join(LineJoin::Round);
        shapes.with(|all| {
            all.iter().filter(|s| s.tool != Tool::Note).fold(g, |g, s| {
                let g = g.stroke_color(paint(if live.get() == Some(s.id) { color::primary() } else { color::foreground() })).begin_path();
                let (a, b) = s.ends();
                match s.tool {
                    Tool::Rect => {
                        let corner = point(px(a.0.min(b.0)), px(a.1.min(b.1)));
                        g.round_rect(bounds(corner, nsh_core::Size::new(px((b.0 - a.0).abs()), px((b.1 - a.1).abs()))), radius::SM)
                    }
                    Tool::Ellipse => {
                        let radii = nsh_core::Size::new(px((b.0 - a.0).abs() / 2.0), px((b.1 - a.1).abs() / 2.0));
                        g.ellipse(point(px((a.0 + b.0) / 2.0), px((a.1 + b.1) / 2.0)), radii, Radians(0.0), Radians(0.0), Radians(std::f32::consts::TAU), false)
                    }
                    _ => s.points[1..].iter().fold(g.move_to(a.0, a.1), |g, p| g.line_to(p.0, p.1)),
                }
                .stroke()
            })
        })
    });
    let put = move |tool: Tool, at: Spot| {
        let id = next_id.with(|n| {
            *n += 1;
            *n - 1
        });
        let points = if tool == Tool::Note { vec![at] } else { vec![at, at] };
        shapes.update(|all| all.push(Shape { id, tool, points, note: String::new() }));
        live.set(Some(id));
    };
    let on_live = move |change: &dyn Fn(&mut Shape)| {
        shapes.update(|all| {
            if let Some(shape) = all.iter_mut().find(|s| Some(s.id) == live.get_untracked()) {
                change(shape);
            }
        });
    };
    let rub = move |p: Spot| shapes.update(|all| all.retain(|s| !s.hit(p)));
    let board = drawing
        .absolute()
        .inset(space::S0)
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(props.label)
        .focusable(true)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .claim_touches(TouchClaim::on_start())
        .keep_touches(true)
        .on_responder_grant(move |e: &ResponderEvent| {
            let p = local(e.location);
            begin();
            held.replace(untracked(current));
            match untracked(current) {
                Tool::Select => {
                    live.set(shapes.with_untracked(|all| all.iter().rfind(|s| s.hit(p)).map(|s| s.id)));
                    moving.set(p);
                }
                Tool::Eraser => rub(p),
                tool => put(tool, p),
            }
        })
        .on_responder_move(move |e: &ResponderEvent| {
            let p = local(e.location);
            match held.with(|t| *t) {
                Tool::Select => {
                    let from = moving.get_untracked();
                    on_live(&|s| s.points.iter_mut().for_each(|q| *q = (q.0 + p.0 - from.0, q.1 + p.1 - from.1)));
                    moving.set(p);
                }
                Tool::Eraser => rub(p),
                Tool::Note => {}
                Tool::Pen => on_live(&|s| s.points.push(p)),
                _ => on_live(&|s| s.points[1] = p),
            }
        })
        .on_responder_release(move |_: &ResponderEvent| finish())
        .on_responder_terminate(move |_: &ResponderEvent| finish());
    let note = move |id: ReadSignal<u32>, _: ReadSignal<usize>| {
        let id = id.get_untracked();
        let of = move |read: fn(&Shape) -> SharedString| shapes.with(|all| all.iter().find(|s| s.id == id).map(read)).unwrap_or_default();
        let at = move || shapes.with(|all| all.iter().find(|s| s.id == id).map(|s| s.points[0])).unwrap_or_default();
        let words = move || of(|s| s.note.clone().into());
        let input = nsh_base::input()
            .multiline(true)
            .value(move || words().to_string())
            .label(props.label)
            .auto_focus(untracked(words).is_empty())
            .on_focus(begin)
            .on_blur(finish)
            .on_change(move |t: &str| shapes.update(|all| all.iter_mut().filter(|s| s.id == id).for_each(|s| s.note = t.to_string())))
            .font_family(text::BODY.font)
            .text_size(text::BODY.size)
            .line_height(text::BODY.line_height)
            .text_color(color::card_foreground);
        let card = view()
            .w(px(NOTE.0))
            .min_h(px(NOTE.1))
            .p(space::S3)
            .rounded(radius::MD)
            .border(stroke::BORDER)
            .border_color(move || if live.get() == Some(id) { color::primary() } else { color::border() })
            .bg(color::card)
            .shadow(shadow::SM)
            .focus_within(ringed)
            .child(input);
        view()
            .absolute()
            .left(move || px(at().0))
            .top(move || px(at().1))
            .pointer_events(move || if current() == Tool::Note { PointerEvents::Auto } else { PointerEvents::None })
            .child(appear(view()).child(card))
    };
    let notes = computed(move || shapes.with(|all| all.iter().filter(|s| s.tool == Tool::Note).map(|s| s.id).collect::<Vec<_>>()));
    let called = move |n: usize| props.names.with(|t| t.get(n).filter(|w| says(w)).cloned().unwrap_or_default());
    let tools = move || nsh_base::toolbar().accessibility_label(move || Some(props.label.get())).p(space::S1).gap(space::S0_5).children((0..TOOLS.len()).map(move |n| {
        named(move || called(n), move || tool(move || chosen.get() == n).accessibility_label(move || Some(called(n))).on_change(move |_: &bool| chosen.set(n)).child(icon().glyph(TOOLS[n].1).size(Size::Small)))
    }));
    let action = move |glyph: IconGlyph, name: usize, off: Prop<bool>| icon_button().glyph(glyph).label(move || word(name)).variant(IconButtonVariant::Ghost).size(Size::Small).disabled(off);
    let clear = move || {
        begin();
        shapes.set(vec![]);
        finish();
    };
    let percent = move || format!("{:.0}%", ZOOMS[zoom.get()] * 100.0);
    let magnifier = face(nsh_base::button(), || ButtonVariant::Ghost)
        .accessibility_label(move || Some(SharedString::from(format!("{} {}", word(3), percent()).trim_start().to_string())))
        .on_press(move || zoom.update(|z| *z = (*z + 1) % ZOOMS.len()))
        .h(touch_height(size::CONTROL_SMALL))
        .min_w(touch_min())
        .items_center()
        .justify_center()
        .px(space::S2_5)
        .child(typeset(text(percent), text::CAPTION).tabular_nums());
    let history = move || raised().child(view()
        .flex_row()
        .gap(if is_desktop() { space::S0 } else { space::S3 })
        .p(if is_desktop() { space::S0 } else { space::S1_5 })
        .child(named(move || word(0), move || action(IconGlyph::Undo, 0, Prop::bind(move || past.with(Vec::is_empty))).on_press(undo)))
        .child(named(move || word(1), move || action(IconGlyph::Redo, 1, Prop::bind(move || future.with(Vec::is_empty))).on_press(redo)))
        .child(named(move || word(2), move || action(IconGlyph::Trash, 2, Prop::bind(move || shapes.with(Vec::is_empty))).on_press(clear))));
    let over = || view().absolute().left(space::S3).right(space::S3).pointer_events(PointerEvents::BoxNone);
    view().w_full().gap(space::S2).child(caption(text(props.label).number_of_lines(1))).child(
        view()
            .relative()
            .w_full()
            .h(move || height(props.size.get()))
            .rounded(radius::LG)
            .border(stroke::BORDER)
            .border_color(color::border)
            .bg(color::card)
            .overflow_hidden()
            .on_layout(move |b: &Bounds<Points>| area.set((b.size.width.0, b.size.height.0)))
            .child(layer(area, move || ZOOMS[zoom.get()]).bind_transform(TransformKind::Scale, &scale).child(board).child(each(move || notes.get(), |id: &u32| *id, note)))
            .child(over().top(space::S3).flex_row().justify_between().child(raised().child(magnifier)).child(when(move || (0..3).any(|at| !word(at).is_empty()), history)))
            .child(over().bottom(space::S3).items_center().child(when(move || (0..TOOLS.len()).any(|n| !called(n).is_empty()), move || raised().child(scroll().horizontal().child(tools()))))),
    )
}

#[cfg(test)]
mod tests {
    use super::{Tool, shape};

    #[test]
    fn a_shape_keeps_only_points_there_are() {
        let read = shape(1, &[1.0, 0.0, 0.0, f64::NAN, 5.0, 1e300, 2.0, 8.0, 9.0]).unwrap();
        assert_eq!((read.tool, read.points), (Tool::Pen, vec![(0.0, 0.0), (8.0, 9.0)]));
        assert!(shape(1, &[2.0, 0.0, 0.0, f64::INFINITY, 1.0]).is_none() && shape(1, &[f64::NAN, 0.0, 0.0, 1.0, 1.0]).is_none() && shape(1, &[]).is_none());
    }
}
