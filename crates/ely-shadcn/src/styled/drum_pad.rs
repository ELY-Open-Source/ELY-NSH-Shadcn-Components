//! 0313 DrumPad: rubber pads in rows of four that fire on touch-down; a hit nearer the middle row plays harder, the pad lights to its velocity and a ring rings out from it (reference image 3 key strips, image 1 accent fills).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`DrumPad`]; `rubber` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DrumPadVariant {
    /// Bone pads lighting in accent.
    #[default]
    Rubber,
    /// Ink pads lighting in signal color.
    Ink,
}

/// The props of [`DrumPad`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DrumPadProps {
    /// Each pad's name; four pads to a row.
    #[prop(default)]
    pub pads: Prop<Vec<SharedString>>,
    /// The velocity readout with `{value}`, then what screen readers call a pad with `{name}` (empty: the name).
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DrumPadVariant>,
    /// The pad height: 48, 64 or 96 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`DrumPad`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DrumPadEvent {
    /// A pad was hit, with a velocity in `1..=127`.
    #[args(pad, velocity)]
    Hit(u32, u32),
}

/// Pads to a row.
const ROW: usize = 4;
/// The velocity of a hit from the keyboard or a screen reader.
const KEYED: u32 = 100;

fn tall(size: Size) -> f32 {
    match size {
        Size::Small => space::S8.0,
        Size::Default => space::S9.0,
        Size::Large => space::S9.0 + space::S6.0,
    }
}

/// Drum pads: touch-down fires at once, before the finger lifts; Enter, Space and, while a pad has focus, the number keys fire at a fixed velocity.
#[component]
pub fn DrumPad(props: DrumPadProps, cx: Scope<DrumPadEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let name = move |i: usize| props.pads.with(|p| p.get(i).cloned().unwrap_or_default());
    let last = signal(None::<(usize, u32)>);
    let ink = move || props.variant.get() == DrumPadVariant::Ink;
    let lit = move || if ink() { color::signal() } else { color::accent() };
    let (focused, strike) = (signal(0_u32), signal(None::<(usize, u64)>));
    effect(move || {
        if focused.get() == 0 {
            return;
        }
        for n in 1..=props.pads.with(Vec::len).min(9) {
            on_key_with(&n.to_string(), KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| {
                strike.set(Some((n - 1, strike.get_untracked().map_or(0, |(_, k)| k + 1))));
            });
        }
    });
    let pad = move |i: usize| {
        let (glow, ring) = (animated_value(0.0), animated_value(0.0));
        let hit = move |velocity: u32| {
            last.set(Some((i, velocity)));
            glow.set(velocity as f32 / 127.0);
            animate(&glow, 0.0, motion::SLOW, motion::OUT);
            if !reduce_motion() {
                ring.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::EMPHASIS).easing(motion::OUT));
            }
            cx.emit(DrumPadEvent::Hit(i as u32, velocity));
        };
        effect(move || {
            if strike.get().is_some_and(|(k, _)| k == i) {
                untracked(move || hit(KEYED));
            }
        });
        let h = move || tall(props.size.get());
        state_transition(view())
            .role(AccessibilityRole::Button)
            .focusable(true)
            .on_focus(move || focused.set(focused.get_untracked() + 1))
            .on_blur(move || focused.set(focused.get_untracked().saturating_sub(1)))
            .label(move || {
                let pattern = word(1);
                if pattern.is_empty() { name(i) } else { SharedString::from(pattern.replace("{name}", &name(i))) }
            })
            .on_press_down(move |e: &PressEvent| {
                let half = touch_height(px(h())).0 / 2.0;
                let off = ((e.position.y.0 - half).abs() / half).min(1.0);
                hit((127.0 * (1.0 - 0.6 * off)).round().max(1.0) as u32);
            })
            .on_press(move |e: &PressEvent| {
                if e.clicks == 0 {
                    hit(KEYED);
                }
            })
            .relative()
            .flex_1()
            .h(move || touch_height(px(h())))
            .p(space::S2)
            .rounded(radius::MICRO)
            .border(stroke::BORDER)
            .border_color(color::foreground)
            .bg(move || if ink() { color::inverse() } else { color::card() })
            .overflow_hidden()
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(
                canvas(move || {
                    let dot = if ink() { color::inverse_line() } else { color::border() };
                    let mut p = Painter::new().fill_color(nsh_core::prelude::color(dot));
                    for row in 0..8 {
                        for col in 0..16 {
                            p = p.fill_rect(space::S2.0 + col as f32 * space::S3.0, space::S5.0 + row as f32 * space::S3.0, stroke::HAIRLINE.0, stroke::HAIRLINE.0);
                        }
                    }
                    p
                })
                .absolute()
                .inset(space::S0),
            )
            .child(view().absolute().inset(space::S0).bg(lit).bind_opacity(&glow))
            .child(
                view()
                    .absolute()
                    .inset(space::S0)
                    .items_center()
                    .justify_center()
                    .child(
                        view()
                            .size(move || px(h() * 0.6))
                            .rounded(radius::PILL)
                            .border(stroke::BORDER)
                            .border_color(lit)
                            .bind_transform(TransformKind::Scale, &ring.interpolate(&[0.0, 1.0], &[0.4, 1.8]))
                            .bind_opacity(&ring.interpolate(&[0.0, 0.1, 1.0], &[0.0, 1.0, 0.0])),
                    ),
            )
            .child(typeset(text(move || name(i)), text::MICRO).uppercase().text_color(move || if ink() { color::inverse_foreground() } else { color::foreground() }))
            .child(typeset(text(format!("{:02}", i + 1)), text::MICRO).absolute().right(space::S2).bottom(space::S2).text_color(color::muted_foreground))
    };
    let rows = move || {
        let count = props.pads.with(Vec::len);
        view()
            .gap(space::S2)
            .children((0..count.div_ceil(ROW)).map(|r| view().flex_row().gap(space::S2).children((r * ROW..(r * ROW + ROW).min(count)).map(pad))))
            .into_element()
    };
    view()
        .w_full()
        .gap(space::S2)
        .child(dynamic(rows))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .accessible(true)
                .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
                .child(view().w(space::S1).h(space::S4).bg(lit))
                .child(typeset(text(move || last.get().map(|(i, v)| format!("{} {}", name(i), word(0).replace("{value}", &v.to_string()))).unwrap_or_default()), text::LABEL).text_color(color::foreground)),
        )
}
