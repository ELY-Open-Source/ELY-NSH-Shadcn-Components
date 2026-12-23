//! 0239 VolumeControl: a speaker key that mutes and a level rail, or a row of LED segments lighting up to the level, its top two vermilion (reference image 2 LED rows, image 3 0051 sliders).

use nsh_base::SliderValue;
use nsh_core::{PointerEvents, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        text::typeset,
    },
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`VolumeControl`]; `bar` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum VolumeControlVariant {
    /// A rail with a vermilion fill.
    #[default]
    Bar,
    /// LED segments; the top two light vermilion.
    Meter,
}

/// The props of [`VolumeControl`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VolumeControlProps {
    /// What screen readers call the level.
    pub label: Prop<SharedString>,
    /// The level, 0 to 1.
    #[prop(default)]
    pub value: Prop<f64>,
    /// What screen readers call the key while sound plays.
    #[prop(default)]
    pub mute: Prop<SharedString>,
    /// What screen readers call the key while muted.
    #[prop(default)]
    pub unmute: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<VolumeControlVariant>,
    /// The rail length and key side.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`VolumeControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VolumeControlEvent {
    /// The level moved.
    #[args(value)]
    Change(f64),
    /// The key muted (true) or restored the sound.
    #[args(muted)]
    Mute(bool),
}

/// LED segments in the meter.
const SEGMENTS: usize = 12;
/// Segments at the top lit vermilion.
const HOT: usize = 2;

/// The rail length at `size`.
fn length(size: Size) -> Points {
    match size {
        Size::Small => space::S9 * 2.0,
        Size::Default => space::S9 * 3.0,
        Size::Large => space::S9 * 4.0,
    }
}

/// The key mutes and keeps the level to restore; a drag or the arrow keys set the level and unmute.
#[component]
pub fn VolumeControl(props: VolumeControlProps, cx: Scope<VolumeControlEvent>) -> impl IntoElement {
    let level = signal(props.value.get_untracked());
    effect(move || level.set(props.value.get()));
    let muted = signal(false);
    let shown = move || if muted.get() { 0.0 } else { level.get().clamp(0.0, 1.0) };
    let meter = move || props.variant.get() == VolumeControlVariant::Meter;
    let key = icon_button()
        .glyph(move || if shown() == 0.0 { IconGlyph::VolumeOff } else { IconGlyph::Volume })
        .label(Prop::bind(move || if muted.get() { props.unmute.get() } else { props.mute.get() }))
        .variant(IconButtonVariant::Quiet)
        .size(props.size)
        .on_press(move || {
            let next = !muted.get_untracked();
            muted.set(next);
            cx.emit(VolumeControlEvent::Mute(next));
        });
    let leds = view()
        .absolute()
        .inset(space::S0)
        .flex_row()
        .items_center()
        .gap(stroke::BORDER)
        .pointer_events(PointerEvents::None)
        .style_when(move || !meter(), |s| s.hidden())
        .children((0..SEGMENTS).map(move |i| {
            let lit = move || shown() * SEGMENTS as f64 >= i as f64 + 0.5;
            let hot = i >= SEGMENTS - HOT;
            state_transition(view())
                .flex_grow(1.0)
                .basis(space::S0)
                .h(space::S3)
                .rounded(radius::KEY)
                .bg(move || match (lit(), hot) {
                    (false, _) => color::led_off(),
                    (true, true) => color::accent(),
                    (true, false) => color::foreground(),
                })
        }).collect::<Vec<_>>());
    let control = nsh_base::slider()
        .value(move || Some(SliderValue::Single(shown())))
        .min(0.0)
        .max(1.0)
        .step(0.01)
        .accessibility_label(move || Some(props.label.get()))
        .on_change(move |next: &SliderValue| {
            let at = next.end();
            muted.set(false);
            level.set(at);
            cx.emit(VolumeControlEvent::Change(at));
        })
        .w(move || length(props.size.get()))
        .track_style(|s| s.w_full().h(touch_height(space::S7)).justify_center())
        .indicator_style(move |s| if meter() { s.h(space::S3).w_full().bg(AdaptiveColor::TRANSPARENT) } else { s.h(space::S1).w_full().bg(color::led_off).border(stroke::HAIRLINE).border_color(color::border) })
        .range_style(move |s| s.bg(move || if meter() { AdaptiveColor::TRANSPARENT } else { color::accent() }))
        .thumb_style(move |s| state_transition(if meter() { s.w(stroke::BORDER).h(space::S5) } else { s.size(space::S4).rounded(radius::KEY) }))
        .thumb_class(Some(SharedString::from(format!("bg-foreground data-dragging:bg-accent focus-visible:outline-[{}px] focus-visible:outline-ring", stroke::BORDER.0))));
    view()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .child(key)
        .child(view().relative().child(leds).child(control))
        .child(typeset(text(move || SharedString::from(format!("{:03.0}", shown() * 100.0))), text::LABEL).w(space::S6).text_color(move || if muted.get() { color::muted_foreground() } else { color::foreground() }))
}
