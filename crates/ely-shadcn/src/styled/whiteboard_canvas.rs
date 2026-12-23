//! 0265 WhiteboardCanvas: a board to sketch on with pen, line, box, ellipse and notes, an eraser and a select tool, undo and redo (reference image 1 line drawings, image 6 dot grid).

use nsh_core::{
    TransformKind,
    canvas::{LineCap, LineJoin},
    keymap::When,
    prelude::*,
};

use crate::{
    ButtonVariant, IconButtonVariant, IconGlyph, Size, button, icon,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{icon_button::icon_button, text::typeset, text_field::caption},
    tokens::{color, dot, motion, radius, size, space, stroke, text},
};

/// The look of a [`WhiteboardCanvas`]; `dots` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum WhiteboardCanvasVariant {
    /// A dot grid.
    #[default]
    Dots,
    /// Ruled squares, an engineering pad.
    Ruled,
}

/// The props of [`WhiteboardCanvas`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WhiteboardCanvasProps {
    /// What screen readers call the board.
    pub label: Prop<SharedString>,
    /// The seven tool names, shown for the tool in hand, in the order select, pen, line, box, ellipse, text, eraser.
    #[prop(default)]
    pub tools: Prop<Vec<SharedString>>,
    /// What screen readers call each tool, in the order of `tools`.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The words: undo, redo, clear, zoom.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// A note pinned to the board at first; none without it.
    #[prop(default)]
    pub note: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<WhiteboardCanvasVariant>,
    /// The board height: 320, 224 or 448 pt.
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
    Text,
    Eraser,
}

/// The tools in order, with their glyphs.
const TOOLS: [(Tool, IconGlyph); 7] = [
    (Tool::Select, IconGlyph::Pointer),
    (Tool::Pen, IconGlyph::Pen),
    (Tool::Line, IconGlyph::Line),
    (Tool::Rect, IconGlyph::Rect),
    (Tool::Ellipse, IconGlyph::Ellipse),
    (Tool::Text, IconGlyph::Type),
    (Tool::Eraser, IconGlyph::Eraser),
];

/// A drawn shape or a note.
#[derive(Debug, Clone, PartialEq)]
struct Shape {
    tool: Tool,
    points: Vec<(f32, f32)>,
    note: String,
}

impl Shape {
    /// Whether `p` falls on it, within `reach`.
    fn hit(&self, p: (f32, f32), reach: f32) -> bool {
        let near = |a: (f32, f32)| (a.0 - p.0).hypot(a.1 - p.1) < reach;
        match self.tool {
            Tool::Rect | Tool::Ellipse | Tool::Text => {
                let (a, b) = (self.points[0], *self.points.last().unwrap_or(&self.points[0]));
                let b = if self.tool == Tool::Text { (a.0 + NOTE.0, a.1 + NOTE.1) } else { b };
                (a.0.min(b.0) - reach..=a.0.max(b.0) + reach).contains(&p.0) && (a.1.min(b.1) - reach..=a.1.max(b.1) + reach).contains(&p.1)
            }
            _ => self.points.iter().any(|&a| near(a)),
        }
    }
}

/// A note's size.
const NOTE: (f32, f32) = (space::S9.0 * 2.5, space::S9.0 + space::S2.0);
/// The undo steps kept.
const HISTORY: usize = 50;
/// The zoom steps.
const ZOOMS: [f32; 3] = [1.0, 1.5, 0.75];

/// The board height at `size`.
fn height(size: Size) -> Points {
    match size {
        Size::Small => space::S9 * 3.5,
        Size::Default => space::S9 * 5.0,
        Size::Large => space::S9 * 7.0,
    }
}

/// A whiteboard: the shape being drawn runs vermilion and settles to ink as the finger lifts, notes drop onto the board with a pin, and the tool in hand names itself beside the keys.
#[component]
pub fn WhiteboardCanvas(props: WhiteboardCanvasProps, cx: Scope<WhiteboardCanvasEvent>) -> impl IntoElement {
    let ruled = move || props.variant.get() == WhiteboardCanvasVariant::Ruled;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let first = props.note.get_untracked().to_string();
    let shapes = signal(if first.is_empty() { Vec::new() } else { vec![Shape { tool: Tool::Text, points: vec![(space::S4.0, space::S4.0)], note: first }] });
    let (past, future) = (signal(Vec::<Vec<Shape>>::new()), signal(Vec::<Vec<Shape>>::new()));
    let tool = signal(1usize);
    let (drawing, moving) = (signal(false), signal(None::<(usize, (f32, f32))>));
    let zoom = signal(0usize);
    let scale = animated_value(1.0);
    effect(move || animate(&scale, ZOOMS[zoom.get()], motion::BASE, motion::OUT));
    let area = signal((0.0_f32, 0.0_f32));
    let save = move || {
        past.update(|p| {
            p.push(shapes.get_untracked());
            if p.len() > HISTORY {
                p.remove(0);
            }
        });
        future.set(Vec::new());
    };
    let report = move || cx.emit(WhiteboardCanvasEvent::Change(shapes.with_untracked(Vec::len) as u32));
    let undo = move || {
        let Some(last) = past.get_untracked().last().cloned() else { return };
        past.update(|p| {
            p.pop();
        });
        future.update(|f| f.push(shapes.get_untracked()));
        shapes.set(last);
        report();
    };
    let redo = move || {
        let Some(next) = future.get_untracked().last().cloned() else { return };
        future.update(|f| {
            f.pop();
        });
        past.update(|p| p.push(shapes.get_untracked()));
        shapes.set(next);
        report();
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        on_key_with("mod+z", KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| undo());
        on_key_with("mod+shift+z", KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| redo());
        for (n, key) in ["v", "p", "l", "r", "o", "t", "e"].iter().enumerate() {
            on_key_with(key, KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| tool.set(n));
        }
    });
    let local = move |p: Point<Points>| {
        let k = ZOOMS[zoom.get_untracked()];
        (p.x.0 / k, p.y.0 / k)
    };
    let board = canvas(move || {
        let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
        let (w, h) = area.get();
        let k = ZOOMS[zoom.get()];
        let mut g = Painter::new();
        if ruled() {
            g = g.line_width(stroke::HAIRLINE.0).stroke_color(paint(color::border())).begin_path();
            let mut at = dot::PITCH.0 * 3.0;
            while at < w.max(h) / k {
                g = g.move_to(at, 0.0).line_to(at, h / k).move_to(0.0, at).line_to(w / k, at);
                at += dot::PITCH.0 * 3.0;
            }
            g = g.stroke();
        } else {
            g = g.fill_color(paint(color::border()));
            let mut y = dot::PITCH.0 * 2.0;
            while y < h / k {
                let mut x = dot::PITCH.0 * 2.0;
                while x < w / k {
                    g = g.fill_rect(x, y, stroke::HAIRLINE.0, stroke::HAIRLINE.0);
                    x += dot::PITCH.0 * 2.0;
                }
                y += dot::PITCH.0 * 2.0;
            }
        }
        g = g.line_width(stroke::BORDER.0).line_cap(LineCap::Round).line_join(LineJoin::Round);
        shapes.with(move |all| {
            let last = all.len().saturating_sub(1);
            for (i, s) in all.iter().enumerate() {
                let live = (drawing.get() && i == last) || moving.get().is_some_and(|m| m.0 == i);
                g = g.stroke_color(paint(if live { color::accent() } else { color::foreground() })).begin_path();
                let (a, b) = (s.points[0], *s.points.last().unwrap_or(&s.points[0]));
                match s.tool {
                    Tool::Pen | Tool::Line => {
                        g = g.move_to(a.0, a.1);
                        let ends = [b];
                        for &(x, y) in if s.tool == Tool::Pen { &s.points[1..] } else { &ends[..] } {
                            g = g.line_to(x, y);
                        }
                    }
                    Tool::Rect => g = g.move_to(a.0, a.1).line_to(b.0, a.1).line_to(b.0, b.1).line_to(a.0, b.1).close_path(),
                    Tool::Ellipse => {
                        let (cx0, cy0, rx, ry) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0, (b.0 - a.0).abs() / 2.0, (b.1 - a.1).abs() / 2.0);
                        g = g.ellipse(Point::new(px(cx0), px(cy0)), nsh_core::Size::new(px(rx.max(stroke::HAIRLINE.0)), px(ry.max(stroke::HAIRLINE.0))), Radians(0.0), Radians(0.0), Radians(std::f32::consts::TAU), false);
                    }
                    _ => continue,
                }
                g = g.stroke();
            }
            g
        })
    })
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
        let current = TOOLS[tool.get_untracked()].0;
        match current {
            Tool::Select => {
                let hit = shapes.with_untracked(|all| all.iter().rposition(|s| s.hit(p, space::S3.0)));
                if let Some(i) = hit {
                    save();
                    moving.set(Some((i, p)));
                }
            }
            Tool::Eraser => {
                save();
                shapes.update(|all| all.retain(|s| !s.hit(p, space::S3.0)));
            }
            Tool::Text => {
                save();
                shapes.update(|all| all.push(Shape { tool: Tool::Text, points: vec![p], note: String::new() }));
            }
            _ => {
                save();
                drawing.set(true);
                shapes.update(|all| all.push(Shape { tool: current, points: vec![p, p], note: String::new() }));
            }
        }
    })
    .on_responder_move(move |e: &ResponderEvent| {
        let p = local(e.location);
        match TOOLS[tool.get_untracked()].0 {
            Tool::Select => {
                let Some((i, from)) = moving.get_untracked() else { return };
                shapes.update(|all| {
                    if let Some(s) = all.get_mut(i) {
                        for q in &mut s.points {
                            q.0 += p.0 - from.0;
                            q.1 += p.1 - from.1;
                        }
                    }
                });
                moving.set(Some((i, p)));
            }
            Tool::Eraser => shapes.update(|all| all.retain(|s| !s.hit(p, space::S3.0))),
            Tool::Pen => shapes.update(|all| {
                if let Some(s) = all.last_mut() {
                    s.points.push(p);
                }
            }),
            Tool::Text => {}
            _ => shapes.update(|all| {
                if let Some(s) = all.last_mut() {
                    *s.points.last_mut().expect("a shape starts with two points") = p;
                }
            }),
        }
    })
    .on_responder_release(move |_: &ResponderEvent| {
        drawing.set(false);
        moving.set(None);
        report();
    })
    .on_responder_terminate(move |_: &ResponderEvent| {
        drawing.set(false);
        moving.set(None);
    });
    let note = move |i: usize| {
        let drop = animated_value(if reduce_motion() { 0.0 } else { -space::S4.0 });
        animate(&drop, 0.0, motion::BASE, motion::OUT);
        let at = move || shapes.with(|all| all.get(i).map_or((0.0, 0.0), |s| s.points[0]));
        let body = signal(shapes.with_untracked(|all| all.get(i).map(|s| s.note.clone()).unwrap_or_default()));
        let card = view()
            .w(px(NOTE.0))
            .min_h(px(NOTE.1))
            .p(space::S2)
            .border(stroke::BORDER)
            .border_color(move || if moving.get().is_some_and(|m| m.0 == i) { color::accent() } else { color::foreground() })
            .bg(color::muted)
            .bind_transform(TransformKind::TranslateY, &drop)
            .child(view().absolute().top(-space::S1).left(space::S2).size(space::S2).bg(color::accent))
            .child(
                nsh_base::input()
                    .multiline(true)
                    .value(body)
                    .label(props.label)
                    .auto_focus(body.with_untracked(String::is_empty))
                    .on_change(move |t: &str| {
                        body.set(t.to_string());
                        shapes.update(|all| {
                            if let Some(s) = all.get_mut(i) {
                                s.note = t.to_string();
                            }
                        });
                    })
                    .font_family(text::BODY.font)
                    .text_size(text::BODY.size)
                    .line_height(text::BODY.line_height)
                    .text_color(color::foreground)
                    .caret_color(move || nsh_core::prelude::color(color::ring())),
            );
        view()
            .absolute()
            .left(move || px(at().0))
            .top(move || px(at().1))
            .pointer_events(move || if TOOLS[tool.get()].0 == Tool::Text { PointerEvents::Auto } else { PointerEvents::None })
            .child(card)
    };
    let key = move |n: usize| {
        let on = move || tool.get() == n;
        state_transition(
            nsh_base::toggle()
                .accessibility_label(move || props.names.with(|t| t.get(n).cloned()))
                .pressed(on)
                .on_change(move |_: &bool| tool.set(n))
                .size(touch_height(size::CONTROL))
                .items_center()
                .justify_center()
                .rounded(radius::KEY)
                .bg(move || if on() { color::inverse() } else { AdaptiveColor::TRANSPARENT })
                .text_color(move || if on() { color::inverse_foreground() } else { color::foreground() })
                .hover(|s| s.bg(color::muted))
                .focus(|s| s.bg(color::ring))
                .child(icon().glyph(TOOLS[n].1).size(Size::Small)),
        )
    };
    let notes = move || shapes.with(|all| all.iter().enumerate().filter(|(_, s)| s.tool == Tool::Text).map(|(i, _)| i).collect::<Vec<_>>());
    view()
        .w_full()
        .gap(space::S2)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(space::S1)
                .child(view().flex_row().p(space::S1).border(stroke::BORDER).border_color(color::foreground).rounded(radius::MICRO).accessible(true).role(AccessibilityRole::Toolbar).label(props.label).children((0..TOOLS.len()).map(key)))
                .child(typeset(text(move || props.tools.with(|t| t.get(tool.get()).cloned().unwrap_or_default())), text::LABEL).px(space::S2).text_color(color::accent))
                .child(view().flex_1())
                .child(icon_button().glyph(IconGlyph::Undo).label(move || word(0)).variant(IconButtonVariant::Quiet).size(Size::Small).disabled(Prop::bind(move || past.with(Vec::is_empty))).on_press(undo))
                .child(icon_button().glyph(IconGlyph::Redo).label(move || word(1)).variant(IconButtonVariant::Quiet).size(Size::Small).disabled(Prop::bind(move || future.with(Vec::is_empty))).on_press(redo))
                .child(icon_button().glyph(IconGlyph::Search).label(move || word(3)).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || zoom.update(|z| *z = (*z + 1) % ZOOMS.len())))
                .child(button().label(move || word(2)).variant(ButtonVariant::Outline).size(Size::Small).disabled(Prop::bind(move || shapes.with(Vec::is_empty))).on_press(move || {
                    save();
                    shapes.set(Vec::new());
                    report();
                })),
        )
        .child(
            view()
                .relative()
                .w_full()
                .h(move || height(props.size.get()))
                .border(stroke::BORDER)
                .border_color(color::foreground)
                .bg(color::card)
                .overflow_hidden()
                .on_layout(move |b: &Bounds<Points>| area.set((b.size.width.0, b.size.height.0)))
                .child(
                    view()
                        .absolute()
                        .inset(space::S0)
                        .origin_top_left()
                        .bind_transform(TransformKind::Scale, &scale)
                        .child(board)
                        .child(each(notes, |i: &usize| *i, move |i: ReadSignal<usize>, _: ReadSignal<usize>| note(i.get_untracked()))),
                )
                .child(typeset(text(move || format!("{:.0}%", ZOOMS[zoom.get()] * 100.0)), text::MICRO).absolute().right(space::S2).bottom(space::S2).pointer_events(PointerEvents::None).text_color(color::muted_foreground)),
        )
}
