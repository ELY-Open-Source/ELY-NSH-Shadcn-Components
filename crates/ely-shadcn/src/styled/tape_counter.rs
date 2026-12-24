//! 0325 TapeCounter: a count on four wheels whose digits roll the short way round, with a button that sets it to zero.

use nsh_core::{TransformKind, element::linked_signal, prelude::*};

use crate::{
    Size,
    motion::spring,
    styled::{
        button::{ButtonVariant, button},
        knob::paint,
        look::says,
        segment_display::screen,
        text::typeset,
    },
    tokens::{TypeStyle, color, motion, opacity, space, stroke, text},
};

/// The look of a [`TapeCounter`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TapeCounterVariant {
    /// Wheels in the card color.
    #[default]
    Default,
    /// Wheels in the primary color.
    Filled,
}

/// The props of [`TapeCounter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TapeCounterProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The count; after 9999 it starts at 0 again, under 0 it goes on from 9999. A reset holds until the app sets another.
    #[prop(default)]
    pub value: Prop<i32>,
    /// The reset button's label (empty: no button), then what screen readers say after the label: `{value}` is the count.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TapeCounterVariant>,
    /// The digits' type: 14, 24 or 36 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`TapeCounter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TapeCounterEvent {
    /// The reset button set the count to zero.
    Reset,
}

/// The wheels, and the counts they can show.
const WHEELS: u32 = 4;
const COUNTS: i32 = 10_i32.pow(WHEELS);

/// The digits of a wheel; after the 9 comes the next 0.
const REEL: &str = "0\n1\n2\n3\n4\n5\n6\n7\n8\n9\n0";

/// The digits of a turn.
const TURN: i32 = 10;

/// The share of a wheel at its top and bottom that turns out of sight.
const EDGE: f32 = 0.15;

/// The type of a digit at `size`.
fn figure(size: Size) -> TypeStyle {
    match size {
        Size::Small => TypeStyle { weight: text::STAT.weight, ..text::BODY },
        Size::Default => text::STAT,
        Size::Large => text::STAT_LARGE,
    }
}

/// Four wheels in one window; screen readers hear the label and the count.
#[component]
pub fn TapeCounter(props: TapeCounterProps, cx: Scope<TapeCounterEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let count = linked_signal(move || props.value.get().rem_euclid(COUNTS));
    let filled = move || props.variant.get() == TapeCounterVariant::Filled;
    let digit = move |wheel: u32| (count.get() / 10_i32.pow(WHEELS - 1 - wheel)) % TURN;
    // Each wheel's turns run on past 9 and under 0, so that it can go the short way round.
    let turns: [(Stored<i32>, AnimatedValue); WHEELS as usize] = std::array::from_fn(|wheel| {
        let first = untracked(|| digit(wheel as u32));
        (stored(first), animated_value(first as f32))
    });
    effect(move || {
        for (wheel, (at, turn)) in turns.into_iter().enumerate() {
            let ahead = (digit(wheel as u32) - at.get()).rem_euclid(TURN);
            if ahead != 0 {
                let to = at.get() + if ahead <= TURN / 2 { ahead } else { ahead - TURN };
                at.replace(to);
                spring(&turn, to as f32, motion::GENTLE);
            }
        }
    });
    let edges = || {
        let stop = |alpha: f32, at: f32| ColorStop::from((paint(color::foreground().opacity(alpha)), percentage(at)));
        vec![stop(0.0, 0.0), stop(1.0, EDGE), stop(1.0, 1.0 - EDGE), stop(0.0, 1.0)]
    };
    let wheels = dynamic(move || {
        let style = figure(props.size.get());
        let high = style.line_height + space::S2;
        let wheel = move |wheel: usize| {
            let reel = typeset(text(REEL), TypeStyle { line_height: high, tracking: 0.0, ..style }).tabular_nums().text_center().flex_shrink_0();
            let rule = move || if filled() { color::primary_foreground().opacity(opacity::ERROR_RING) } else { color::border() };
            view().px(style.size / 4.0).border_l(if wheel == 0 { space::S0 } else { stroke::BORDER }).border_color(rule).child(
                view()
                    .h(high)
                    .overflow_hidden()
                    .mask_linear(deg(180.0), edges)
                    .child(reel.bind_transform(TransformKind::TranslateY, &turns[wheel].1.modulo(TURN as f32).mul(-high.0))),
            )
        };
        view().flex_row().accessibility_elements_hidden(true).children((0..WHEELS as usize).map(wheel))
    });
    let window = screen(filled)
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(move || SharedString::from(format!("{} {}", props.label.get(), word(1).replace("{value}", &format!("{:04}", count.get()))).trim().to_string()))
        .overflow_hidden()
        .child(wheels);
    let reset = move || {
        count.set(0);
        cx.emit(TapeCounterEvent::Reset);
    };
    let button = dynamic(move || (!word(0).is_empty()).then(|| button().label(word(0)).variant(ButtonVariant::Outline).size(Size::Small).on_press(reset)));
    view().flex_row().flex_wrap().items_center().gap(space::S3).child(window).child(button)
}
