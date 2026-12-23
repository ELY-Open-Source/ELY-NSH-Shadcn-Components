//! 0138 SignaturePad: a framed pad drawn on with a finger or a pointer over a signing line, with undo and clear (reference image 1 line drawings, image 6 dot grid).

use nsh_core::{
    TransformKind,
    canvas::{LineCap, LineJoin},
    prelude::*,
};

use crate::{
    ButtonVariant, Size, button,
    motion::animate,
    styled::text::typeset,
    tokens::{color, dot, motion, radius, space, stroke, text},
};

/// The look of a [`SignaturePad`]; `line` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SignaturePadVariant {
    /// A clear pad over the signing line.
    #[default]
    Line,
    /// A dot grid under the ink.
    Grid,
}

/// The props of [`SignaturePad`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SignaturePadProps {
    /// What screen readers call the pad.
    pub label: Prop<SharedString>,
    /// Shown on the empty pad.
    #[prop(default)]
    pub prompt: Prop<SharedString>,
    /// The clear key's label.
    pub clear: Prop<SharedString>,
    /// The undo key's label.
    pub undo: Prop<SharedString>,
    /// The status line once signed.
    #[prop(default)]
    pub signed: Prop<SharedString>,
    /// The caption under the signing line.
    #[prop(default)]
    pub baseline: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SignaturePadVariant>,
    /// The pad height: 192, 128 or 256 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`SignaturePad`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SignaturePadEvent {
    /// A stroke ended, or undo or clear: the strokes left.
    #[args(strokes)]
    Change(u32),
}

/// A drawn stroke, in points from the pad's corner.
type Stroke = Vec<(f32, f32)>;

/// A signing pad; the stroke in progress draws vermilion and settles to ink as the finger lifts, the prompt fades away.
#[component]
pub fn SignaturePad(props: SignaturePadProps, cx: Scope<SignaturePadEvent>) -> impl IntoElement {
    let grid = move || props.variant.get() == SignaturePadVariant::Grid;
    let tall = move || match props.size.get() {
        Size::Small => space::S9 * 2.0,
        Size::Default => space::S9 * 3.0,
        Size::Large => space::S9 * 4.0,
    };
    let (strokes, drawing, area) = (signal(Vec::<Stroke>::new()), signal(false), signal((0.0_f32, 0.0_f32)));
    let count = move || strokes.with(Vec::len) as u32;
    let report = move || cx.emit(SignaturePadEvent::Change(count()));
    let empty = animated_value(1.0);
    effect(move || animate(&empty, if count() == 0 { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let ink = canvas(move || {
        let (w, h) = area.get();
        let line = h - space::S7.0;
        let mut p = Painter::new();
        if grid() {
            p = p.fill_color(paint(color::border()));
            let mut y = dot::PITCH.0;
            while y < h {
                let mut x = dot::PITCH.0;
                while x < w {
                    p = p.fill_rect(x, y, stroke::HAIRLINE.0, stroke::HAIRLINE.0);
                    x += dot::PITCH.0;
                }
                y += dot::PITCH.0;
            }
        }
        let (mark, at) = (space::S2.0, space::S4.0);
        p = p
            .fill_color(paint(color::foreground()))
            .fill_rect(at, line, w - 2.0 * at, stroke::HAIRLINE.0)
            .line_width(stroke::BORDER.0)
            .stroke_color(paint(color::accent()))
            .begin_path()
            .move_to(at, line - space::S3.0)
            .line_to(at + mark, line - space::S3.0 + mark)
            .move_to(at + mark, line - space::S3.0)
            .line_to(at, line - space::S3.0 + mark)
            .stroke()
            .line_cap(LineCap::Round)
            .line_join(LineJoin::Round);
        strokes.with(move |all| {
            let last = all.len().saturating_sub(1);
            for (i, s) in all.iter().enumerate() {
                let live = drawing.get() && i == last;
                p = p.stroke_color(paint(if live { color::accent() } else { color::foreground() })).begin_path();
                if let Some(&(x, y)) = s.first() {
                    p = p.move_to(x, y).line_to(x, y);
                }
                for &(x, y) in s.iter().skip(1) {
                    p = p.line_to(x, y);
                }
                p = p.stroke();
            }
            p
        })
    })
    .accessible(true)
    .role(AccessibilityRole::Image)
    .label(props.label)
    .absolute()
    .inset(space::S0)
    .on_layout(move |b: &Bounds<Points>| area.set((b.size.width.0, b.size.height.0)))
    .claim_touches(TouchClaim::on_start())
    .keep_touches(true)
    .on_responder_grant(move |e: &ResponderEvent| {
        drawing.set(true);
        strokes.update(|s| s.push(vec![(e.location.x.0, e.location.y.0)]));
    })
    .on_responder_move(move |e: &ResponderEvent| {
        strokes.update(|s| {
            if let Some(last) = s.last_mut() {
                last.push((e.location.x.0, e.location.y.0));
            }
        });
    })
    .on_responder_release(move |_: &ResponderEvent| {
        drawing.set(false);
        report();
    })
    .on_responder_terminate(move |_: &ResponderEvent| {
        drawing.set(false);
        report();
    });
    view()
        .w_full()
        .gap(space::S2)
        .child(
            view()
                .relative()
                .w_full()
                .h(tall)
                .rounded(radius::MICRO)
                .border(stroke::BORDER)
                .border_color(move || if drawing.get() { color::ring() } else { color::foreground() })
                .bg(color::card)
                .overflow_hidden()
                .child(
                    view()
                        .absolute()
                        .top(space::S0)
                        .left(space::S0)
                        .right(space::S0)
                        .bottom(space::S7)
                        .items_center()
                        .justify_center()
                        .pointer_events(PointerEvents::None)
                        .bind_opacity(&empty)
                        .bind_transform(TransformKind::TranslateY, &empty.interpolate(&[0.0, 1.0], &[-space::S2.0, 0.0]))
                        .child(typeset(text(props.prompt), text::BODY).text_color(color::muted_foreground)),
                )
                .child(
                    typeset(text(props.baseline), text::MICRO)
                        .uppercase()
                        .absolute()
                        .left(space::S4)
                        .bottom(space::S4)
                        .pointer_events(PointerEvents::None)
                        .text_color(color::muted_foreground),
                )
                .child(ink),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(space::S2)
                .child(
                    typeset(text(props.signed), text::BODY)
                        .flex_grow(1.0)
                        .basis(space::S9)
                        .text_color(color::foreground)
                        .bind_opacity(&empty.interpolate(&[0.0, 1.0], &[1.0, 0.0])),
                )
                .child(
                    button().label(props.undo).variant(ButtonVariant::Quiet).size(Size::Small).disabled(Prop::bind(move || count() == 0)).on_press(move || {
                        strokes.update(|s| {
                            s.pop();
                        });
                        report();
                    }),
                )
                .child(
                    button().label(props.clear).variant(ButtonVariant::Outline).size(Size::Small).disabled(Prop::bind(move || count() == 0)).on_press(move || {
                        strokes.set(Vec::new());
                        report();
                    }),
                ),
        )
}
