//! 0311 ToggleLever: a row of lever switches, each with a stop for every one of its named positions.

use nsh_core::{canvas::LineCap, element::linked_signal, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_min,
    motion::{spring, state_transition},
    styled::{
        knob::paint,
        look::{named, ringed, says},
        text::typeset,
    },
    tokens::{color, motion, radius, shadow, size, space, stroke, text},
};

/// The look of a [`ToggleLever`]; `bat` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ToggleLeverVariant {
    /// A bat that tips from its pivot to the position.
    #[default]
    Bat,
    /// A block that slides over the position.
    Rocker,
}

/// The props of [`ToggleLever`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToggleLeverProps {
    /// The levers' names, in order; an empty one leaves its lever out.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The names of each lever's positions, from the top down.
    #[prop(default)]
    pub positions: Prop<Vec<Vec<SharedString>>>,
    /// Each lever's position, 0 the top one; a missing one is 0. The levers keep where they were thrown until the app sets another list.
    #[prop(default)]
    pub values: Prop<Vec<u32>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ToggleLeverVariant>,
    /// The height of a position: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`ToggleLever`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToggleLeverEvent {
    /// A lever landed in a position: the lever's index, then the position's.
    #[args(lever, position)]
    Change(u32, u32),
}

/// The width of a slot.
const SLOT: Points = space::S8;

/// The weight of a bat between its pivot and its tip.
const STEM: f32 = space::S2.0;

/// The radius of a bat's tip.
const TIP: f32 = space::S2.0 + stroke::BORDER.0;

/// The radius of a bat's pivot.
const PIVOT: f32 = space::S2_5.0;

/// The room between a rocker's block and its slot.
const INSET: Points = space::S0_5;

/// A slot `tall` high with a bat that tips from the middle to `travel`, the first position at 0 and each `pitch` on.
fn bat(travel: AnimatedValue, pitch: f32, tall: f32) -> View {
    let tip = travel.interpolate(&[0.0, (tall - pitch).max(stroke::BORDER.0)], &[pitch / 2.0, tall - pitch / 2.0]);
    let drawing = canvas(move || {
        let (mid, pivot, round) = (SLOT.0 / 2.0 - stroke::BORDER.0, tall / 2.0 - stroke::BORDER.0, std::f32::consts::TAU);
        let tip = tip.sub(stroke::BORDER.0);
        Painter::new()
            .fill_color(paint(color::card()))
            .stroke_color(paint(color::input()))
            .line_width(stroke::BORDER.0)
            .begin_path()
            .arc(mid, pivot, PIVOT, 0.0, round)
            .fill()
            .stroke()
            .fill_color(paint(color::primary()))
            .stroke_color(paint(color::primary()))
            .line_cap(LineCap::Round)
            .line_width(STEM)
            .begin_path()
            .move_to(mid, pivot)
            .line_to(mid, &tip)
            .stroke()
            .begin_path()
            .arc(mid, &tip, TIP, 0.0, round)
            .fill()
    });
    view().rounded(radius::FULL).child(drawing.absolute().inset(space::S0))
}

/// A slot with a block that slides over the position at `travel`.
fn rocker(travel: AnimatedValue, pitch: f32, tall: f32) -> View {
    let far = tall - pitch;
    let held = travel.interpolate(&[0.0, far.max(stroke::BORDER.0)], &[0.0, far]);
    let block = view()
        .absolute()
        .top(INSET)
        .left(INSET)
        .right(INSET)
        .h(px(pitch) - (INSET + stroke::BORDER) * 2.0)
        .items_center()
        .justify_center()
        .rounded(radius::SM)
        .bg(color::primary)
        .shadow(shadow::SM)
        .bind_translate_y(&held)
        .child(view().w(space::S3).h(stroke::LINE).rounded(radius::FULL).bg(color::primary_foreground));
    view().rounded(radius::MD).child(block)
}

/// A press or Space throws a lever to its next position, the up and down arrows move it by one, and a drag drops it in the nearest.
#[component]
pub fn ToggleLever(props: ToggleLeverProps, cx: Scope<ToggleLeverEvent>) -> impl IntoElement {
    let pitch = move || match props.size.get() {
        Size::Small => size::CONTROL_SMALL.0,
        Size::Default => size::CONTROL.0,
        Size::Large => size::CONTROL_LARGE.0,
    };
    let lever = move |i: usize| {
        let names = computed(move || props.positions.with(|p| p.get(i).cloned().unwrap_or_default()));
        let count = move || names.with(Vec::len).max(1);
        let name = Prop::bind(move || props.labels.with(|l| l.get(i).cloned().unwrap_or_default()));
        let thrown = linked_signal(move || props.values.with(|v| v.get(i).copied().unwrap_or_default()) as usize);
        let at = computed(move || thrown.get().min(count() - 1));
        let travel = animated_value(untracked(|| at.get() as f32 * pitch()));
        let last = stored(untracked(pitch));
        effect(move || {
            let (to, pitch) = (at.get() as f32 * pitch(), pitch());
            if last.replace(pitch) == pitch { spring(&travel, to, motion::SNAP) } else { travel.set(to) }
        });
        let throw = move |to: usize| {
            let to = to.min(count() - 1);
            thrown.set(to);
            spring(&travel, to as f32 * pitch(), motion::SNAP);
            cx.emit(ToggleLeverEvent::Change(i as u32, to as u32));
        };
        let focused = signal(false);
        effect(move || {
            if !focused.get() {
                return;
            }
            let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
            on_key_with("up", keys, move |_| throw(at.get().saturating_sub(1)));
            on_key_with("down", keys, move |_| throw(at.get() + 1));
        });
        let slot = dynamic(move || {
            let (pitch, tall) = (pitch(), pitch() * count() as f32);
            let slot = if props.variant.get() == ToggleLeverVariant::Rocker { rocker(travel, pitch, tall) } else { bat(travel, pitch, tall) };
            state_transition(slot.w(SLOT).h(px(tall)).border(stroke::BORDER).border_color(color::border).bg(color::muted).group_focus_visible(ringed))
        });
        let spoken = move || {
            let at = names.with(|n| n.get(at.get()).filter(|w| says(w)).cloned().unwrap_or_default());
            SharedString::from(if at.is_empty() { name.get().to_string() } else { format!("{}: {at}", name.get()) })
        };
        let control = view()
            .group()
            .min_w(touch_min())
            .flex_shrink_0()
            .min_h(touch_min())
            .items_start()
            .cursor(Cursor::Pointer)
            .role(AccessibilityRole::Button)
            .label(spoken)
            .focusable(true)
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .on_press(move || throw((at.get() + 1) % count()))
            .pan_values(None, Some(&travel))
            .on_pan_end(move |e: &PanEvent| throw((e.value_y.expect("a lever's pan binds its travel") / pitch()).round().max(0.0) as usize))
            .child(slot);
        let legend = move |word: ReadSignal<SharedString>, index: ReadSignal<usize>| {
            let on = move || at.get() == index.get();
            let words = move || {
                state_transition(typeset(text(word).number_of_lines(1), text::BODY))
                    .style_when(on, |s| s.font_weight(FontWeight(text::LABEL.weight)))
                    .text_color(move || if on() { color::foreground() } else { color::muted_foreground() })
                    .line_height(move || px(pitch()))
            };
            // A stop without a name keeps its place beside the slot.
            view().h(move || px(pitch())).child(named(move || word.get(), words))
        };
        view()
            .max_w(relative(1.0))
            .gap(space::S3)
            .child(typeset(text(name), text::LABEL).text_color(color::foreground))
            .child(view().flex_row().gap(space::S3).child(control).child(view().flex_shrink(1.0).min_w(space::S0).child(each(names, SharedString::clone, legend))))
    };
    let levers = computed(move || props.labels.with(Vec::len));
    view().flex_row().flex_wrap().gap(space::S10).child(dynamic(move || (0..levers.get()).map(|i| named(move || props.labels.with(|l| l.get(i).cloned().unwrap_or_default()), move || lever(i))).collect::<Vec<_>>()))
}
