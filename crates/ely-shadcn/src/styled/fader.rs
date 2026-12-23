//! 0305 Fader: a vertical value in the look of reference image 4, its cap dragged on the UI thread.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_slop,
    behavior::dial::Dial,
    tokens::{color, radius, size, space, stroke},
};

/// The look of a [`Fader`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FaderVariant {
    /// Ink cap (image 4 FADERBANK CH 01).
    #[default]
    Default,
    /// Accent cap (image 4 FADERBANK CH 03).
    Filled,
}

/// The props of [`Fader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FaderProps {
    /// The value, in `min..=max`.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The value at the bottom.
    #[prop(default)]
    pub min: Prop<f32>,
    /// The value at the top.
    #[prop(default = 1.0)]
    pub max: Prop<f32>,
    /// The step the value snaps to; 0 moves freely.
    #[prop(default)]
    pub step: Prop<f32>,
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FaderVariant>,
    /// The track: 128, 160 or 224 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No moving; drawn in the disabled color.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Fader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FaderEvent {
    /// A drag ended or a key moved it to this value.
    Change(f32),
}

fn height(size: Size) -> f32 {
    match size {
        Size::Small => 2.0 * space::S16.0,
        Size::Default => 2.0 * space::S16.0 + space::S8.0,
        Size::Large => 3.0 * space::S16.0 + space::S8.0,
    }
}

/// Scale marks on each side of the slot, every third one long.
const MARKS: u32 = 12;

/// A vertical slot between scale marks and a flat cap with a center line, moved by a drag or the keys.
#[component]
pub fn Fader(props: FaderProps, cx: Scope<FaderEvent>) -> impl IntoElement {
    let cap = space::S6.0;
    let span = move || height(props.size.get()) - cap;
    let dial = Dial::new(props.value, props.min, props.max, props.step, span(), true);
    effect(move || dial.resize(span()));
    let travel = dial.travel.interpolate(&[0.0, span()], &[0.0, span()]);
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let width = size::CONTROL_LARGE.0;
    let scale = canvas(move || {
        let (h, off) = (height(props.size.get()), props.disabled.get());
        let mid = width / 2.0;
        let ink = if off {
            color::muted_foreground()
        } else {
            color::foreground()
        };
        let mut p = Painter::new()
            .fill_color(paint(ink))
            .fill_rect(mid - space::S1.0 / 2.0, cap / 2.0, space::S1.0, h - cap)
            .line_width(stroke::BORDER.0);
        for i in 0..=MARKS {
            let y = cap / 2.0 + (h - cap) * i as f32 / MARKS as f32;
            let reach = if i % 3 == 0 { space::S3.0 } else { space::S2.0 };
            p = p
                .stroke_color(paint(if i % 3 == 0 {
                    ink
                } else {
                    color::muted_foreground()
                }))
                .begin_path()
                .move_to(mid - space::S1.0 - reach, y)
                .line_to(mid - space::S1.0, y)
                .move_to(mid + space::S1.0, y)
                .line_to(mid + space::S1.0 + reach, y)
                .stroke();
        }
        p
    })
    .absolute()
    .inset(space::S0);
    let line = view().w_full().h(stroke::BORDER).bg(move || {
        match (props.disabled.get(), props.variant.get()) {
            (true, _) => color::background(),
            (false, FaderVariant::Default) => color::primary_foreground(),
            (false, FaderVariant::Filled) => color::primary_foreground(),
        }
    });
    let thumb = view()
        .absolute()
        .top(space::S0)
        .left(px((width - space::S8.0) / 2.0))
        .w(space::S8)
        .h(px(cap))
        .rounded(radius::SM)
        .justify_center()
        .px(space::S1)
        .bg(move || match (props.disabled.get(), props.variant.get()) {
            (true, _) => color::muted_foreground(),
            (false, FaderVariant::Default) => color::primary(),
            (false, FaderVariant::Filled) => color::primary(),
        })
        .border(stroke::BORDER)
        .border_color(move || {
            if props.disabled.get() {
                color::muted_foreground()
            } else {
                color::foreground()
            }
        })
        .bind_translate_y(&travel)
        .child(line);
    let fader = view()
        .w(px(width))
        .h(move || px(height(props.size.get())))
        .hit_slop(move || touch_slop(nsh_core::Size::new(px(width), px(height(props.size.get())))))
        .rounded(radius::MD)
        .border(stroke::BORDER)
        .border_color(AdaptiveColor::TRANSPARENT)
        .focus(|s| s.border_color(color::ring))
        .child(scale)
        .child(thumb);
    dial.control(
        fader,
        props.label,
        props.disabled,
        |v| format!("{v:.2}"),
        move |v| cx.emit(FaderEvent::Change(v)),
    )
}
