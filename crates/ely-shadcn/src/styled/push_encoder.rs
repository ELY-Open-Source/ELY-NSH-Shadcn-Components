//! 0312 PushEncoder: turn to browse a list shown in an LCD window, push to load; the knob dips under the push, the window's loaded row takes a lamp and the readout flashes (reference image 4 knob faces, image 4 LCD readouts).

use std::f32::consts::PI;

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    behavior::dial::Dial,
    motion::animate,
    styled::text::typeset,
    tokens::{color, dial, motion, radius, space, stroke, text},
};

/// The look of a [`PushEncoder`]; `window` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PushEncoderVariant {
    /// The list in an ink LCD window beside the knob.
    #[default]
    Window,
    /// The list on the panel, ruled in ink.
    Panel,
}

/// The props of [`PushEncoder`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PushEncoderProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The options it browses.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// The push action's name, then the readout with `{value}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The option browsed to.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PushEncoderVariant>,
    /// The knob: 48, 64 or 96 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`PushEncoder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PushEncoderEvent {
    /// The knob came to rest on this option.
    #[args(index)]
    Change(u32),
    /// The knob was pushed on this option.
    #[args(index)]
    Push(u32),
}

fn face(size: Size) -> f32 {
    match size {
        Size::Small => space::S8.0,
        Size::Default => space::S9.0,
        Size::Large => space::S9.0 + space::S6.0,
    }
}

/// A push encoder: a press or Enter pushes; drags, arrows and screen reader swipes browse.
#[component]
pub fn PushEncoder(props: PushEncoderProps, cx: Scope<PushEncoderEvent>) -> impl IntoElement {
    let at = signal(props.value.get_untracked());
    effect(move || at.set(props.value.get()));
    let loaded = signal(None::<u32>);
    let count = move || props.options.with(Vec::len);
    let option = move |i: i64| props.options.with(|o| if i < 0 { None } else { o.get(i as usize).cloned() });
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let knob = Dial::new(Prop::bind(move || at.get() as f32), Prop::from(0.0), Prop::bind(move || count().saturating_sub(1).max(1) as f32), Prop::from(1.0), dial::TRAVEL.0, true);
    let angle = knob.travel.interpolate(&[0.0, knob.span.get_untracked()], &[2.0 * PI, 0.0]);
    let (dip, flash) = (animated_value(1.0), animated_value(0.0));
    let push = move || {
        let i = at.get_untracked();
        loaded.set(Some(i));
        if !reduce_motion() {
            dip.keyframes([Keyframe::new(1.0), Keyframe::new(0.9), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
        }
        flash.set(1.0);
        animate(&flash, 0.0, motion::SLOW, motion::OUT);
        cx.emit(PushEncoderEvent::Push(i));
    };
    let focused = signal(false);
    effect(move || {
        if focused.get() {
            on_key_with("enter", KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| push());
        }
    });
    let side = move || face(props.size.get());
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let body = canvas(move || {
        let (mid, r) = (side() / 2.0, side() / 2.0 - stroke::BORDER.0);
        let mut p = Painter::new().fill_color(paint(color::card())).stroke_color(paint(color::foreground())).line_width(stroke::BORDER.0).begin_path().arc(mid, mid, r, 0.0, 2.0 * PI).fill().stroke();
        p = p.fill_color(paint(color::muted())).begin_path().arc(mid, mid, r * 0.55, 0.0, 2.0 * PI).fill();
        p = p.save().translate(mid, mid).rotate(&angle).stroke_color(paint(color::muted_foreground())).line_width(stroke::HAIRLINE.0);
        for i in 0..20 {
            let a = i as f32 * PI / 10.0;
            p = p.begin_path().move_to(r * 0.7 * a.cos(), r * 0.7 * a.sin()).line_to((r - space::S1.0) * a.cos(), (r - space::S1.0) * a.sin()).stroke();
        }
        p.fill_color(paint(color::accent())).fill_rect(-space::S1.0 / 2.0, -r + space::S1.0, space::S1.0, r * 0.35).restore()
    })
    .size(move || px(side()))
    .bind_transform(TransformKind::Scale, &dip);
    let control = knob
        .control(
            view()
                .rounded(radius::PILL)
                .border(stroke::FOCUS)
                .border_color(AdaptiveColor::TRANSPARENT)
                .focus(|s| s.border_color(color::ring))
                .hit_slop(move || touch_slop(nsh_core::Size::new(px(side()), px(side()))))
                .on_press(push)
                .child(body),
            props.label,
            Prop::from(false),
            move |v| option(v as i64).unwrap_or_default().to_string(),
            move |v| {
                at.set(v as u32);
                cx.emit(PushEncoderEvent::Change(v as u32));
            },
        )
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false));
    let panel = move || props.variant.get() == PushEncoderVariant::Panel;
    let line = move |off: i64| {
        let i = move || at.get() as i64 + off;
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .h(space::S5)
            .px(space::S2)
            .bg(move || if off == 0 { color::accent() } else { AdaptiveColor::TRANSPARENT })
            .child(view().size(space::S1).bg(color::signal).style_when(move || loaded.get().map(i64::from) != Some(i()), |s| s.opacity(0.0)))
            .child(
                typeset(text(move || option(i()).unwrap_or_default()), text::LABEL)
                    .number_of_lines(1)
                    .text_color(move || match (off == 0, panel()) {
                        (true, _) => color::accent_foreground(),
                        (false, true) => color::muted_foreground(),
                        (false, false) => color::inverse_line(),
                    }),
            )
    };
    let window = view()
        .flex_1()
        .min_w(space::S9)
        .py(space::S1)
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if panel() { color::card() } else { color::inverse() })
        .accessible(true)
        .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
        .child(line(-1))
        .child(line(0))
        .child(line(1));
    let readout = view()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .child(view().w(space::S1).h(space::S4).bg(color::accent).bind_opacity(&flash))
        .child(typeset(text(move || loaded.get().map(|i| word(1).replace("{value}", &option(i as i64).unwrap_or_default())).unwrap_or_else(|| word(0).to_string())), text::LABEL).text_color(color::foreground));
    view().gap(space::S2).child(view().flex_row().items_center().gap(space::S3).child(control).child(window)).child(readout)
}
