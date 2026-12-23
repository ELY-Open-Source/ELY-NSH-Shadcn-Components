//! 0307 FaderBank: a row of channel faders and a ruled-off main fader; each strip reads its level in dB above the cap, flashes its rule when the level lands and lights a clip lamp above unity (reference image 4 fader slots, image 4 LCD readouts).

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_height,
    motion::animate,
    styled::{
        fader::{FaderVariant, fader},
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`FaderBank`]; `strips` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FaderBankVariant {
    /// Each channel on its own card strip.
    #[default]
    Strips,
    /// Channels flush on one plate, split by hairlines.
    Flush,
}

/// The props of [`FaderBank`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FaderBankProps {
    /// What screen readers call the bank.
    pub label: Prop<SharedString>,
    /// Each channel's name.
    #[prop(default)]
    pub channels: Prop<Vec<SharedString>>,
    /// The main fader's name, then the level readout with `{value}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Each channel's level in dB, then the main level.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FaderBankVariant>,
    /// The faders' height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`FaderBank`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FaderBankEvent {
    /// A fader moved: its index (the main fader comes after the channels) and its level in dB.
    #[args(channel, value)]
    Change(u32, f32),
}

/// The bottom of the fader throw, in dB.
const FLOOR: f32 = -60.0;
/// The top of the fader throw, in dB.
const CEILING: f32 = 6.0;

/// A fader bank: levels run from -60 to +6 dB in half-dB steps; on phones the bank scrolls sideways.
#[component]
pub fn FaderBank(props: FaderBankProps, cx: Scope<FaderBankEvent>) -> impl IntoElement {
    let levels = signal(props.values.get_untracked());
    effect(move || levels.set(props.values.get()));
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let count = move || props.channels.with(Vec::len);
    let flush = move || props.variant.get() == FaderBankVariant::Flush;
    let strip = move |i: usize| {
        let main = i == count();
        let level = move || levels.with(|l| l.get(i).copied().unwrap_or(FLOOR));
        let name = move || if main { word(0) } else { props.channels.with(|c| c.get(i).cloned().unwrap_or_default()) };
        let flash = animated_value(0.0);
        view()
            .items_center()
            .gap(space::S2)
            .w(touch_height(size::CONTROL_LARGE + space::S4))
            .py(space::S3)
            .rounded(move || if flush() { radius::NONE } else { radius::MICRO })
            .border(move || if flush() { space::S0 } else { stroke::HAIRLINE })
            .border_l(if main { stroke::FOCUS } else { stroke::HAIRLINE })
            .border_color(color::foreground)
            .bg(move || if flush() { AdaptiveColor::TRANSPARENT } else { color::card() })
            .child(view().size(space::S2).rounded(radius::PILL).bg(move || if level() > 0.0 { color::destructive() } else { color::led_off() }))
            .child(
                view()
                    .items_center()
                    .child(typeset(text(move || word(1).replace("{value}", &format!("{:+.1}", level()))), text::MICRO).text_color(color::foreground))
                    .child(view().w_full().h(stroke::BORDER).bg(color::accent).bind_opacity(&flash)),
            )
            .child(
                fader()
                    .value(move || level())
                    .min(FLOOR)
                    .max(CEILING)
                    .step(0.5)
                    .label(move || name())
                    .size(props.size)
                    .variant(if main { FaderVariant::Accent } else { FaderVariant::Outline })
                    .on_change(move |v: &f32| {
                        levels.update(|l| {
                            if l.len() <= i {
                                l.resize(i + 1, FLOOR);
                            }
                            l[i] = *v;
                        });
                        flash.set(1.0);
                        animate(&flash, 0.0, motion::SLOW, motion::OUT);
                        cx.emit(FaderBankEvent::Change(i as u32, *v));
                    }),
            )
            .child(typeset(text(name), text::MICRO).uppercase().number_of_lines(1).text_color(move || if main { color::accent() } else { color::foreground() }))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .child(
            scroll()
                .horizontal()
                .w_full()
                .child(dynamic(move || view().flex_row().gap(move || if flush() { space::S0 } else { space::S1 }).children((0..=count()).map(strip)).into_element())),
        )
}
