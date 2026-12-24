//! 0138 SignaturePad: a pad to sign on with a finger or a pointer, the line thinner the faster it is drawn.

use nsh_core::{
    LiveRegion,
    canvas::{LineCap, LineJoin},
    prelude::*,
};

use crate::{
    ButtonVariant, Size, button,
    motion::animate,
    styled::{
        icon::{IconGlyph, icon},
        look::{self, says},
        text::typeset,
    },
    tokens::{color, motion, space, stroke, text},
};

/// The look of a [`SignaturePad`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SignaturePadVariant {
    /// A card.
    #[default]
    Default,
    /// A quiet fill without a border, for a pad inside another surface.
    Muted,
}

/// The props of [`SignaturePad`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SignaturePadProps {
    /// What screen readers call the pad.
    pub label: Prop<SharedString>,
    /// Shown on the pad until it is signed.
    #[prop(default)]
    pub prompt: Prop<SharedString>,
    /// The label of the button that empties the pad; empty shows no button.
    pub clear: Prop<SharedString>,
    /// The label of the button that takes back the last stroke; empty shows no button.
    pub undo: Prop<SharedString>,
    /// The line beside the buttons once there is a stroke; screen readers hear it.
    #[prop(default)]
    pub signed: Prop<SharedString>,
    /// The caption under the line to sign on.
    #[prop(default)]
    pub baseline: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SignaturePadVariant>,
    /// The height of the pad: 128, 192 or 256 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`SignaturePad`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SignaturePadEvent {
    /// A stroke ended, was taken back or all were cleared: how many are left.
    #[args(strokes)]
    Change(u32),
}

/// Where a stroke went, from the pad's corner, and how wide it was there.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Dot {
    at: Point<Points>,
    width: f32,
}

/// The speed, in points a second, from which on the line is thinnest.
const SWIFT: f32 = 1600.0;

/// How far each point moves the width towards that of its speed.
const FOLLOW: f32 = 0.3;

/// The width of the line drawn at `speed`.
fn width_at(speed: f32) -> f32 {
    let (thin, thick) = (stroke::BORDER.0, stroke::RING.0);
    thick - (thick - thin) * (speed / SWIFT).min(1.0)
}

/// Draws `dots` as curves between the middles of their steps, each as wide as the line was there.
fn trace(mut p: Painter, dots: &[Dot]) -> Painter {
    let Some(mut from) = dots.first().map(|d| d.at) else { return p };
    for step in dots.windows(2) {
        let (a, b) = (step[0].at, step[1].at);
        let to = point((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
        p = p.line_width(step[1].width).begin_path().move_to(from.x.0, from.y.0).quadratic_curve_to(a, to).stroke();
        from = to;
    }
    let last = dots[dots.len() - 1];
    p.line_width(last.width).begin_path().move_to(from.x.0, from.y.0).line_to(last.at.x.0, last.at.y.0).stroke()
}

/// Strokes in the text color over a line to sign on.
#[component]
pub fn SignaturePad(props: SignaturePadProps, cx: Scope<SignaturePadEvent>) -> impl IntoElement {
    let muted = move || props.variant.get() == SignaturePadVariant::Muted;
    let tall = move || match props.size.get() {
        Size::Small => space::S16 * 2.0,
        Size::Default => space::S16 * 3.0,
        Size::Large => space::S16 * 4.0,
    };
    // The stroke under the finger is a drawing of its own, so that each move redraws only it.
    let (strokes, live) = (signal(Vec::<Vec<Dot>>::new()), signal(Vec::<Dot>::new()));
    let signed = computed(move || !strokes.with(Vec::is_empty) || !live.with(Vec::is_empty));
    let report = move || cx.emit(SignaturePadEvent::Change(strokes.with_untracked(Vec::len) as u32));
    let shown = animated_value(0.0);
    effect(move || animate(&shown, if signed.get() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let finish = move || {
        let stroke = live.get_untracked();
        live.set(Vec::new());
        strokes.update(|s| s.push(stroke));
        report();
    };
    let pen = || Painter::new().line_cap(LineCap::Round).line_join(LineJoin::Round).stroke_color(nsh_core::prelude::color(color::foreground()));
    let kept = canvas(move || strokes.with(|all| all.iter().fold(pen(), |p, s| trace(p, s)))).absolute().inset(space::S0).pointer_events(PointerEvents::None);
    let surface = canvas(move || live.with(|dots| trace(pen(), dots)))
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(props.label)
        .absolute()
        .inset(space::S0)
        .cursor(Cursor::Crosshair)
        .claim_touches(TouchClaim::on_start())
        .keep_touches(true)
        .on_responder_grant(move |e: &ResponderEvent| live.set(vec![Dot { at: e.location, width: width_at(0.0) }]))
        .on_responder_move(move |e: &ResponderEvent| {
            live.update(|dots| {
                let before = dots.last().map_or(width_at(0.0), |d| d.width);
                let width = before + (width_at(e.gesture.vx.hypot(e.gesture.vy)) - before) * FOLLOW;
                dots.push(Dot { at: e.location, width });
            });
        })
        .on_responder_release(move |_: &ResponderEvent| finish())
        .on_responder_terminate(move |_: &ResponderEvent| finish());
    let line = view().absolute().left(space::S6).right(space::S6).bottom(space::S10).h(stroke::BORDER).bg(color::input);
    let caption = look::named(move || props.baseline.get(), move || typeset(text(props.baseline).number_of_lines(1), text::CAPTION).absolute().left(space::S6).right(space::S6).bottom(space::S4).text_color(color::muted_foreground));
    let prompt = view()
        .absolute()
        .inset(space::S0)
        .bottom(space::S10)
        .items_center()
        .justify_center()
        .bind_opacity(&shown.interpolate(&[0.0, 1.0], &[1.0, 0.0]))
        .accessibility_elements_hidden(move || signed.get())
        .child(look::named(move || props.prompt.get(), move || typeset(text(props.prompt), text::BODY).max_w(relative(1.0)).text_center().text_color(color::muted_foreground)));
    let status = view()
        .flex_1()
        .min_w(space::S16 * 1.5)
        .flex_row()
        .items_center()
        .gap(space::S2)
        .accessibility_live_region(|| LiveRegion::Polite)
        .bind_opacity(&shown)
        .child(when(move || signed.get() && props.signed.with(|s| says(s)), move || {
            view()
                .flex_row()
                .items_center()
                .gap(space::S1_5)
                .child(view().text_color(color::success).child(icon().glyph(IconGlyph::Check).size(Size::Small)))
                .child(typeset(text(props.signed).number_of_lines(1), text::BODY).flex_shrink(1.0).text_color(color::muted_foreground))
        }));
    let quiet = move |label: Prop<SharedString>| button().label(label).variant(ButtonVariant::Ghost).size(Size::Small).disabled(Prop::bind(move || strokes.with(Vec::is_empty)));
    let undo = when(move || props.undo.with(|u| says(u)), move || {
        quiet(props.undo).on_press(move || {
            strokes.update(|s| {
                s.pop();
            });
            report();
        })
    });
    let clear = when(move || props.clear.with(|c| says(c)), move || {
        quiet(props.clear).on_press(move || {
            strokes.set(Vec::new());
            report();
        })
    });
    look::card(view())
        .w_full()
        .overflow_hidden()
        .style_when(muted, |s| s.bg(color::muted).border_color(AdaptiveColor::TRANSPARENT).shadow_none())
        .child(view().relative().h(tall).child(prompt).child(line).child(caption).child(kept).child(surface))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_x(space::S1)
                .gap_y(if is_desktop() { space::S2 } else { space::S3 })
                .pl(space::S6)
                .pr(space::S3)
                .py(space::S2)
                .border_t(stroke::BORDER)
                .border_color(color::border)
                .child(status)
                .child(undo)
                .child(clear),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_thins_with_speed_and_no_further() {
        assert_eq!((width_at(0.0), width_at(SWIFT), width_at(SWIFT * 9.0)), (stroke::RING.0, stroke::BORDER.0, stroke::BORDER.0));
        assert!(width_at(SWIFT / 2.0) < width_at(SWIFT / 4.0));
    }
}
