//! 0239 VolumeControl: a button that mutes and a track or a row of steps that sets how loud it is.

use nsh_base::SliderValue;
use nsh_core::{element::linked_signal, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        scrubber::{ground, hundredths, played, rail, thumb, thumb_states, within},
        look::{either, named},
        text::typeset,
    },
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`VolumeControl`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum VolumeControlVariant {
    /// A track with a round thumb.
    #[default]
    Default,
    /// Steps that fill up to the level.
    Meter,
}

/// The props of [`VolumeControl`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VolumeControlProps {
    /// What screen readers call the level.
    pub label: Prop<SharedString>,
    /// The level, 0 to 1; the control keeps where it was set until the app sets another.
    #[prop(default)]
    pub value: Prop<f64>,
    /// What screen readers call the button while there is sound.
    #[prop(default)]
    pub mute: Prop<SharedString>,
    /// What screen readers call the button while it is muted.
    #[prop(default)]
    pub unmute: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<VolumeControlVariant>,
    /// The side of the button and the length of the track: 32 and 96, 36 and 128, or 40 and 192 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`VolumeControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VolumeControlEvent {
    /// A drag, a press or a key set the level; it also ends a mute.
    #[args(value)]
    Change(f64),
    /// The button muted the sound (true) or brought it back at the level it had.
    #[args(muted)]
    Mute(bool),
}

/// The steps of the meter.
const STEPS: usize = 12;

/// The least change of the level.
const STEP: f64 = 0.01;

/// The length of the track at `size`.
fn length(size: Size) -> Points {
    match size {
        Size::Small => space::S16 * 1.5,
        Size::Default => space::S16 * 2.0,
        Size::Large => space::S16 * 3.0,
    }
}

/// Arrows move the level by a hundredth; the readout is the level that is heard, 0% while muted.
#[component]
pub fn VolumeControl(props: VolumeControlProps, cx: Scope<VolumeControlEvent>) -> impl IntoElement {
    let level = linked_signal(move || hundredths(within(props.value.get(), 0.0, 1.0, 0.0)));
    let muted = signal(false);
    let heard = move || if muted.get() { 0.0 } else { level.get() };
    // Without the word for one state it keeps the one for the other: what was muted can be heard again.
    let word = move || if muted.get() { either(props.unmute.get(), || props.mute.get()) } else { either(props.mute.get(), || props.unmute.get()) };
    let button = move || icon_button()
        .glyph(move || if heard() == 0.0 { IconGlyph::VolumeOff } else { IconGlyph::Volume })
        .label(Prop::bind(word))
        .variant(IconButtonVariant::Ghost)
        .size(props.size)
        .on_press(move || {
            let next = !muted.get_untracked();
            muted.set(next);
            cx.emit(VolumeControlEvent::Mute(next));
        });
    let control = dynamic(move || {
        let meter = props.variant.get() == VolumeControlVariant::Meter;
        let back = if meter {
            let step = move |i: usize| {
                let lit = move || heard() * STEPS as f64 >= i as f64 + 0.5;
                state_transition(view()).flex_1().h_full().rounded(stroke::BORDER).bg(move || if lit() { color::primary() } else { color::muted() })
            };
            view().absolute().left(space::S0).right(space::S0).h(space::S4).flex_row().gap(stroke::LINE).children((0..STEPS).map(step))
        } else {
            ground()
        };
        let slider = nsh_base::slider()
            .value(move || Some(SliderValue::Single(heard())))
            .min(0.0)
            .max(1.0)
            .step(STEP)
            .accessibility_label(move || Some(props.label.get()))
            .on_change(move |next: &SliderValue| {
                muted.set(false);
                level.set(next.end());
                cx.emit(VolumeControlEvent::Change(next.end()));
            })
            .w_full()
            .track_style(|s| s.w_full().h(touch_height(space::S5)).justify_center())
            .indicator_style(rail)
            .range_style(move |s| if meter { s } else { played(s) })
            // The meter's thumb shows only as the ring of the keyboard focus.
            .thumb_style(move |s| if meter { s.w(space::S1).h(space::S5).rounded(radius::FULL) } else { thumb(s) })
            .thumb_class(Some(thumb_states()));
        view().w(move || length(props.size.get())).justify_center().child(back).child(slider)
    });
    let percent = move || SharedString::from(format!("{:.0}%", heard() * 100.0));
    view()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .child(named(word, button))
        .child(control)
        .child(typeset(text(percent).number_of_lines(1), text::BODY).tabular_nums().w(space::S10).text_right().text_color(color::muted_foreground))
}
