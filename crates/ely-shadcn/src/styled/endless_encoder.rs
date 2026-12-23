//! 0302 EndlessEncoder: a knurled rotary with no end stops; each detent of a vertical drag steps around a ring of parameters, the face keeps turning and three lit lamps chase it round a ring of sixteen (reference image 4 knob faces, image 2 LED rows).

use std::f32::consts::PI;

use nsh_core::{AccessibilityActionDef, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    motion::animate,
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of an [`EndlessEncoder`]; `ring` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum EndlessEncoderVariant {
    /// Bone face inside a ring of lamps.
    #[default]
    Ring,
    /// Ink face without the lamp ring.
    Bare,
}

/// The props of [`EndlessEncoder`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EndlessEncoderProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The ring of parameters it steps through.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The parameter chosen.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The readout with `{value}`.
    #[prop(default)]
    pub readout: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<EndlessEncoderVariant>,
    /// The face: 48, 64 or 96 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What an [`EndlessEncoder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EndlessEncoderEvent {
    /// A drag or a key stepped to this parameter.
    #[args(index)]
    Change(u32),
}

/// Lamps round the face; one detent turns the face by one lamp.
const LAMPS: usize = 16;

fn face(size: Size) -> f32 {
    match size {
        Size::Small => space::S8.0,
        Size::Default => space::S9.0,
        Size::Large => space::S9.0 + space::S6.0,
    }
}

/// An endless encoder: the drag turns the face natively; on release it snaps to the nearest detent and steps, wrapping past either end.
#[component]
pub fn EndlessEncoder(props: EndlessEncoderProps, cx: Scope<EndlessEncoderEvent>) -> impl IntoElement {
    let detent = space::S4.0;
    let travel = animated_value(0.0);
    let (base, at) = (signal(0.0_f32), signal(props.value.get_untracked()));
    effect(move || at.set(props.value.get()));
    let count = move || props.items.with(Vec::len).max(1) as i32;
    let item = move |i: u32| props.items.with(|l| l.get(i as usize).cloned().unwrap_or_default());
    let angle = travel.mul(-2.0 * PI / LAMPS as f32 / detent);
    let step = move |by: i32| {
        if by == 0 {
            return;
        }
        let next = (at.get_untracked() as i32 + by).rem_euclid(count()) as u32;
        let to = base.get_untracked() - by as f32 * detent;
        base.set(to);
        animate(&travel, to, motion::FAST, motion::OUT);
        at.set(next);
        cx.emit(EndlessEncoderEvent::Change(next));
    };
    let ring = move || props.variant.get() == EndlessEncoderVariant::Ring;
    let total = move || face(props.size.get()) + 2.0 * space::S4.0;
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let dial = canvas(move || {
        let (mid, r) = (total() / 2.0, face(props.size.get()) / 2.0);
        let lamp = r + space::S2.0;
        let (fill, line) = if ring() { (color::card(), color::foreground()) } else { (color::inverse(), color::inverse_line()) };
        let mut p = Painter::new();
        if ring() {
            p = p.fill_color(paint(color::led_off()));
            for i in 0..LAMPS {
                let a = i as f32 * 2.0 * PI / LAMPS as f32 - PI / 2.0;
                p = p.begin_path().arc(mid + lamp * a.cos(), mid + lamp * a.sin(), space::S1.0 / 2.0 + stroke::HAIRLINE.0, 0.0, 2.0 * PI).fill();
            }
        }
        p = p.fill_color(paint(fill)).stroke_color(paint(line)).line_width(stroke::BORDER.0).begin_path().arc(mid, mid, r, 0.0, 2.0 * PI).fill().stroke();
        p = p.save().translate(mid, mid).rotate(&angle).stroke_color(paint(line)).line_width(stroke::HAIRLINE.0);
        for i in 0..LAMPS * 2 {
            let a = i as f32 * PI / LAMPS as f32;
            p = p.begin_path().move_to((r - space::S2.0) * a.cos(), (r - space::S2.0) * a.sin()).line_to((r - stroke::BORDER.0) * a.cos(), (r - stroke::BORDER.0) * a.sin()).stroke();
        }
        p = p.fill_color(paint(color::accent())).fill_rect(-space::S1.0 / 2.0, -r + space::S2.0, space::S1.0, r * 0.4);
        if ring() {
            p = p.fill_color(paint(color::accent()));
            for k in 0..3 {
                let a = -PI / 2.0 - k as f32 * 2.0 * PI / LAMPS as f32;
                p = p.global_alpha(1.0 - k as f32 * 0.3).begin_path().arc(lamp * a.cos(), lamp * a.sin(), space::S1.0 / 2.0 + stroke::HAIRLINE.0, 0.0, 2.0 * PI).fill();
            }
        }
        p.restore()
    })
    .size(move || px(total()));
    let action = |name: &str| AccessibilityActionDef { name: name.into(), label: None };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        for (key, by) in [("up", 1), ("right", 1), ("down", -1), ("left", -1)] {
            on_key_with(key, KeyOptions { when: When::NotEditing, repeat: true, ..KeyOptions::default() }, move |_| step(by));
        }
    });
    let control = view()
        .accessible(true)
        .role(AccessibilityRole::Adjustable)
        .label(props.label)
        .accessibility_value(move || Some(nsh_core::AccessibilityValue { min: None, max: None, now: None, text: Some(item(at.get()).to_string().into()), ..Default::default() }))
        .accessibility_actions(vec![action("increment"), action("decrement")])
        .on_accessibility_action(move |name: &str| match name {
            "increment" => step(1),
            "decrement" => step(-1),
            _ => {}
        })
        .focusable(true)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .pan_values(None, Some(&travel))
        .on_pan_end(move |e: &PanEvent| {
            let ended = e.value_y.expect("an encoder's pan binds its travel");
            let by = ((base.get_untracked() - ended) / detent).round() as i32;
            if by == 0 {
                animate(&travel, base.get_untracked(), motion::FAST, motion::OUT);
            }
            step(by);
        })
        .hit_slop(move || touch_slop(nsh_core::Size::new(px(total()), px(total()))))
        .rounded(radius::PILL)
        .border(stroke::FOCUS)
        .border_color(AdaptiveColor::TRANSPARENT)
        .focus(|s| s.border_color(color::ring))
        .child(dial);
    let cells = move || {
        view()
            .flex_row()
            .gap(stroke::BORDER)
            .children((0..count() as u32).map(|i| view().w(space::S3).h(space::S1).bg(move || if at.get() == i { color::accent() } else { color::led_off() })))
            .into_element()
    };
    view()
        .items_center()
        .gap(space::S2)
        .child(control)
        .child(typeset(text(move || props.readout.get().replace("{value}", &item(at.get()))), text::LABEL).text_color(color::foreground))
        .child(dynamic(cells))
}
