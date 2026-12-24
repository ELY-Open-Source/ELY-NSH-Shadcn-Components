//! 0307 FaderBank: a mixer, a fader for each channel and one for the whole mix, its level in dB over each.

use nsh_core::{element::linked_signal, prelude::*};

use crate::{
    Size,
    behavior::dial::Dial,
    styled::{
        fader::{channel, throw},
        icon::{IconGlyph, IconVariant, icon},
        look::{card, named, says},
        text::typeset,
    },
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`FaderBank`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FaderBankVariant {
    /// The channels side by side on one card, a rule before the main fader.
    #[default]
    Default,
    /// Each channel on a card of its own.
    Strips,
}

/// The props of [`FaderBank`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FaderBankProps {
    /// What screen readers call the bank.
    pub label: Prop<SharedString>,
    /// The channels' names, in order.
    #[prop(default)]
    pub channels: Prop<Vec<SharedString>>,
    /// The main fader's name (empty: no main fader), then the line over each fader: `{value}` is its level in dB.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Each channel's level in dB, -60 to 6, then the main level; a missing one is -60. The bank keeps where they were moved until the app sets another list.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FaderBankVariant>,
    /// The faders' height: 128, 160 or 224 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`FaderBank`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FaderBankEvent {
    /// A drag ended or a key moved a fader: its index, the main fader's after the channels', and its level in dB.
    #[args(channel, value)]
    Change(u32, f32),
}

/// The level at the bottom of the throw, in dB.
const FLOOR: f32 = -60.0;

/// The level at the top of the throw, in dB.
const CEILING: f32 = 6.0;

/// The step of a level, in dB.
const STEP: f32 = 0.5;

/// `value` with a sign and `places` decimals, a true minus before it and nothing before zero, a dash where it is no number: the one text of a level.
pub(crate) fn signed(value: f32, places: usize) -> String {
    if !value.is_finite() {
        return "–".to_string();
    }
    let shown = format!("{value:+.places$}");
    if shown.contains(|c: char| ('1'..='9').contains(&c)) { shown.replace('-', "−") } else { shown[1..].to_string() }
}

/// The loudest level of a scale from `floor`: held to it, save where there was none.
pub(crate) fn heard(loudest: f32, floor: f32) -> f32 {
    if loudest.is_finite() { loudest.max(floor) } else { loudest }
}

/// The mark of a level: a `quiet` dot, and a warning sign once it goes `over`.
pub(crate) fn over(over: impl Fn() -> bool + Copy + 'static, quiet: impl Fn() -> AdaptiveColor + Copy + 'static) -> View {
    view().size(size::ICON_SMALL).items_center().justify_center().child(dynamic(move || {
        if over() {
            icon().glyph(IconGlyph::Warning).variant(IconVariant::Destructive).size(Size::Small).into_element()
        } else {
            view().size(space::S1_5).rounded(radius::FULL).bg(quiet).into_element()
        }
    }))
}

/// Faders in steps of half a dB, a mark over each that goes over 0 dB; where they do not fit side by side, the bank scrolls sideways.
#[component]
pub fn FaderBank(props: FaderBankProps, cx: Scope<FaderBankEvent>) -> impl IntoElement {
    let levels = linked_signal(move || props.values.get());
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let count = move || props.channels.with(Vec::len);
    let strips = move || props.variant.get() == FaderBankVariant::Strips;
    let title = move |i: usize| props.channels.with(|c| c.get(i).cloned()).unwrap_or_else(|| word(0));
    let strip = move |i: usize| {
        let main = move || i == count();
        let level = Prop::bind(move || levels.with(|l| l.get(i).copied().unwrap_or(FLOOR)));
        let name = Prop::bind(move || title(i));
        let dial = Dial::new(level, Prop::from(FLOOR), Prop::from(CEILING), Prop::from(STEP), Prop::bind(move || throw(props.size.get())), true);
        let line = move |v: f32| word(1).replace("{value}", &signed(v, 1));
        let moved = move |v: f32| {
            levels.update(|l| {
                l.resize(l.len().max(i + 1), FLOOR);
                l[i] = v;
            });
            cx.emit(FaderBankEvent::Change(i as u32, v));
        };
        let fader = dial.control(channel(dial, props.size, main).on_pan_start(move |_: &PanEvent| dial.follow()), name, Prop::from(false), line, moved);
        let caption = |words: Text| typeset(words.number_of_lines(1), text::CAPTION).tabular_nums();
        let strip = view()
            .items_center()
            .gap(space::S2)
            .w(space::S16)
            .py(space::S4)
            .child(over(move || dial.shown() > 0.0, color::input))
            .child(caption(text(move || line(dial.shown()))).text_color(color::muted_foreground).style_when(move || word(1).is_empty(), |s| s.hidden()))
            .child(fader)
            .child(caption(text(name)).font_weight(FontWeight(text::LABEL.weight)).text_color(color::foreground));
        if strips() { card(strip) } else { strip.border_l(if untracked(main) { stroke::BORDER } else { space::S0 }).border_color(color::border) }
    };
    let bank = dynamic(move || {
        let frame = view().max_w(relative(1.0)).flex_shrink(1.0);
        let row = view().flex_row().children((0..=count()).map(|i| named(move || title(i), move || strip(i))));
        if strips() {
            // The room for the cards' shadows stands outside the bank.
            frame.child(scroll().horizontal().m(-space::S1).child(row.gap(space::S2).p(space::S1)))
        } else {
            card(frame).overflow_hidden().child(scroll().horizontal().child(row.px(space::S2)))
        }
    });
    // Hugs the faders in a column without leaving the middle of a row, and narrows to the width given.
    view().items_start().flex_shrink(1.0).min_h(auto()).role(AccessibilityRole::Group).label(props.label).style_when(move || !(0..=count()).any(|i| says(&title(i))), |s| s.hidden()).child(bank)
}

#[cfg(test)]
mod tests {
    use super::signed;

    #[test]
    fn a_level_is_a_signed_number_or_a_dash() {
        let numbers = (-2000..2000).map(|i| i as f32 * 0.037).chain([f32::MAX, f32::MIN, f32::MIN_POSITIVE, -0.0]);
        for value in numbers {
            for places in 0..4 {
                let shown = signed(value, places);
                let plain = shown.replace('−', "-");
                assert_eq!(plain.parse::<f32>().unwrap(), format!("{value:.places$}").parse::<f32>().unwrap(), "{value}");
                let zero = plain.parse::<f32>().unwrap() == 0.0;
                assert_eq!(shown.starts_with(['+', '−']), !zero, "{shown}");
            }
        }
        for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(signed(value, 1), "–");
        }
    }
}
