//! 0354 ModuleRack: a rack row on drilled rails, modules packed by their HP width; a dragged module lifts and follows the finger natively, the others slide aside to its new slot on release, and the free space counts down (reference image 2 module headers, image 5 graticule).

use nsh_core::{PointerEvents, TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::{measure, typeset},
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`ModuleRack`]; `bone` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ModuleRackVariant {
    /// Bone modules on ink rails.
    #[default]
    Bone,
    /// Ink modules on bone rails.
    Ink,
}

/// The props of [`ModuleRack`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ModuleRackProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The module names, left to right.
    #[prop(default)]
    pub modules: Prop<Vec<SharedString>>,
    /// Each module's width in HP, in the same order.
    #[prop(default)]
    pub values: Prop<Vec<u32>>,
    /// The rack's width in HP.
    #[prop(default = 84)]
    pub total: Prop<u32>,
    /// The width readout with `{n}`, the free readout with `{n}`, and the module name with `{name}` and `{hp}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ModuleRackVariant>,
    /// The row height: 96, 128 or 160 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`ModuleRack`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ModuleRackEvent {
    /// A module moved from one slot to another.
    #[args(from, to)]
    Move(u32, u32),
}

/// A rack row: drag a module, or focus it and use the arrows to move it a slot.
#[component]
pub fn ModuleRack(props: ModuleRackProps, cx: Scope<ModuleRackEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S9.0 + space::S6.0,
        Size::Default => space::S9.0 * 2.0,
        Size::Large => space::S9.0 * 2.0 + space::S6.0,
    };
    let ink = move || props.variant.get() == ModuleRackVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let count = move || props.modules.with(Vec::len).min(props.values.with(Vec::len));
    let (order, wide) = (signal(Vec::<usize>::new()), signal(0.0f32));
    effect(move || order.set((0..count()).collect()));
    let total = move || props.total.get().max(1);
    let hp = move |m: usize| props.values.with(|v| v.get(m).copied().unwrap_or(1)).max(1);
    let unit = move || wide.get() / total() as f32;
    let used = move || (0..count()).map(hp).sum::<u32>();
    let start_of = move |m: usize| order.with(|o| o.iter().take_while(|&&k| k != m).map(|&k| hp(k)).sum::<u32>());
    let reorder = move |from: usize, to: usize| {
        let mut o = order.get_untracked();
        let to = to.min(o.len().saturating_sub(1));
        if from == to || from >= o.len() {
            return;
        }
        let m = o.remove(from);
        o.insert(to, m);
        order.set(o);
        cx.emit(ModuleRackEvent::Move(from as u32, to as u32));
    };
    let rails = canvas(move || {
        let (w, h, n) = (wide.get(), tall(), total());
        let tone = if ink() { color::foreground() } else { color::inverse_foreground() };
        let rail = space::S3.0;
        let mut p = Painter::new().fill_color(nsh_core::prelude::color(if ink() { color::card() } else { color::inverse() })).fill_rect(0.0, 0.0, w, rail).fill_rect(0.0, h - rail, w, rail).fill_color(nsh_core::prelude::color(tone));
        let u = w / n as f32;
        for k in 0..n {
            if k % 2 == 0 {
                let x = k as f32 * u + u / 2.0 - stroke::HAIRLINE.0;
                p = p.fill_rect(x, rail / 2.0 - stroke::HAIRLINE.0, stroke::BORDER.0, stroke::BORDER.0).fill_rect(x, h - rail / 2.0 - stroke::HAIRLINE.0, stroke::BORDER.0, stroke::BORDER.0);
            }
        }
        p
    })
    .absolute()
    .inset(space::S0)
    .pointer_events(PointerEvents::None);
    let focus = signal(None::<usize>);
    effect(move || {
        let Some(m) = focus.get() else {
            return;
        };
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        let slot = move || order.with(|o| o.iter().position(|&k| k == m).unwrap_or(0));
        on_key_with("right", keys.clone(), move |_| reorder(slot(), slot() + 1));
        on_key_with("left", keys.clone(), move |_| reorder(slot(), slot().saturating_sub(1)));
    });
    let module = move |m: usize| {
        let (x, lift) = (animated_value(0.0), animated_value(0.0));
        effect(move || animate(&x, start_of(m) as f32 * unit(), motion::BASE, motion::OUT));
        let name = move || props.modules.with(|n| n.get(m).cloned().unwrap_or_default());
        let jacks = move || hp(m).div_ceil(4).clamp(1, 4);
        let room = move || hp(m) as f32 * unit() - stroke::HAIRLINE.0 - (space::S1.0 + stroke::FOCUS.0) * 2.0;
        let hp_text = move || SharedString::from(word(0).replace("{n}", &hp(m).to_string()));
        state_transition(view())
            .role(AccessibilityRole::Adjustable)
            .focusable(true)
            .label(move || SharedString::from(word(2).replace("{name}", &name()).replace("{hp}", &hp(m).to_string())))
            .on_focus(move || focus.set(Some(m)))
            .on_blur(move || focus.set(None))
            .absolute()
            .left(space::S0)
            .top(space::S2)
            .w(move || px(hp(m) as f32 * unit() - stroke::HAIRLINE.0))
            .h(move || px(tall() - space::S4.0))
            .p(space::S1)
            .gap(space::S2)
            .items_center()
            .rounded(radius::KEY)
            .border(stroke::HAIRLINE)
            .border_color(move || if ink() { color::inverse_foreground() } else { color::foreground() })
            .bg(move || if ink() { color::inverse() } else { color::card() })
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .z_index(move || if focus.get() == Some(m) { 1 } else { 0 })
            .bind_transform(TransformKind::TranslateX, &x)
            .bind_transform(TransformKind::TranslateY, &lift)
            .pan_values(Some(&x), None)
            .on_pan_start(move |_: &PanEvent| animate(&lift, -space::S1.0, motion::FAST, motion::OUT))
            .on_pan_end(move |e: &PanEvent| {
                animate(&lift, 0.0, motion::FAST, motion::OUT);
                let center = e.value_x.expect("a module's pan binds X") + hp(m) as f32 * unit() / 2.0;
                let from = order.with(|o| o.iter().position(|&k| k == m).unwrap_or(0));
                let to = order.with(|o| {
                    let mut edge = 0.0;
                    o.iter().position(|&k| {
                        edge += hp(k) as f32 * unit();
                        center < edge
                    })
                    .unwrap_or(o.len() - 1)
                });
                if from == to {
                    animate(&x, start_of(m) as f32 * unit(), motion::BASE, motion::OUT);
                }
                reorder(from, to);
            })
            .child(typeset(text(name), text::MICRO).whitespace_nowrap().text_color(move || if ink() { color::inverse_foreground() } else { color::foreground() }).style_when(move || measure(&name(), text::MICRO) > room(), |s| s.hidden()))
            .child(view().flex_1().justify_around().children((0..4).map(move |j| view().size(space::S3).rounded(radius::PILL).border(stroke::HAIRLINE).border_color(color::muted_foreground).opacity(move || if j < jacks() { 1.0f32 } else { 0.0 }))))
            .child(typeset(text(hp_text), text::MICRO).whitespace_nowrap().text_color(color::muted_foreground).style_when(move || measure(&hp_text(), text::MICRO) > room(), |s| s.hidden()))
    };
    let free = move || SharedString::from(word(1).replace("{n}", &total().saturating_sub(used()).to_string()));
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .gap(space::S2)
        .child(view().flex_row().justify_end().child(typeset(text(free), text::LABEL).text_color(move || if used() > total() { color::destructive() } else { color::foreground() })))
        .child(
            view()
                .relative()
                .w_full()
                .h(move || touch_height(px(tall())))
                .overflow_hidden()
                .rounded(radius::MICRO)
                .border(stroke::BORDER)
                .border_color(color::foreground)
                .bg(color::hatch)
                .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
                .child(rails)
                .child(dynamic(move || view().absolute().inset(space::S0).pointer_events(PointerEvents::BoxNone).children((0..count()).map(module)).into_element())),
        )
}
