//! 0303 SteppedKnob: a knob that clicks from one named position to the next, the names around it.

use nsh_core::{canvas::LineCap, element::linked_signal, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    behavior::dial::Dial,
    motion::state_transition,
    styled::{
        knob::{GAP, SWING, cap, face, paint, pointer, radians, spot},
        look::{named, ringed, says},
        text::{measure, typeset},
    },
    tokens::{TypeStyle, color, dial, radius, space, stroke, text},
};

/// The look of a [`SteppedKnob`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SteppedKnobVariant {
    /// A cap in the card color.
    #[default]
    Default,
    /// A cap in the primary color.
    Filled,
}

/// The props of [`SteppedKnob`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SteppedKnobProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The positions' names, clockwise from the left stop; where they do not fit around the cap, the chosen one stands under it.
    #[prop(default)]
    pub positions: Prop<Vec<SharedString>>,
    /// The chosen position's index; the knob keeps where it was turned until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SteppedKnobVariant>,
    /// The cap: 48, 64 or 96 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`SteppedKnob`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SteppedKnobEvent {
    /// The knob clicked into this position, or its name was pressed: its index.
    #[args(index)]
    Change(u32),
}

/// The length of a position's tick.
const TICK: Points = space::S1_5;

/// The most positions with a tick each.
const TICKS: usize = 48;

/// The widest the names reach left and right of the knob's middle, so that it fits a small phone.
const REACH: f32 = space::S16.0 * 2.25;

/// The type of a name; its box is as wide as the name in the weight it has while chosen.
const NAME: TypeStyle = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };

/// How far the names stand from the middle and how far they reach to the sides, up and down.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Around {
    r: f32,
    sides: f32,
    up: f32,
    down: f32,
}

/// How many degrees clockwise from the top position `i` of `count` stands.
fn degrees(i: usize, count: usize) -> f32 {
    if count > 1 { SWING * (2.0 * i as f32 / (count - 1) as f32 - 1.0) } else { -SWING }
}

/// The nearest ring, from `r` outwards, on which boxes `widths` wide and `height` tall stand clear of each other and of the square of a knob `half` as wide on each side, as touches see it; none if they reach too far.
fn arrange(widths: &[f32], height: f32, half: f32, r: f32) -> Option<Around> {
    let place = |r: f32, i: usize| {
        let (y, x) = radians(degrees(i, widths.len())).sin_cos();
        (x * (r + widths[i] / 2.0), y * (r + height / 2.0))
    };
    let apart = |r: f32| {
        (0..widths.len()).all(|i| {
            let (x, y) = place(r, i);
            let clear = x.abs() - widths[i] / 2.0 >= half || y.abs() - height / 2.0 >= half;
            clear && (0..i).all(|j| {
                let (to_x, to_y) = place(r, j);
                (to_x - x).abs() >= (widths[j] + widths[i]) / 2.0 || (to_y - y).abs() >= height
            })
        })
    };
    let steps = ((REACH - r) / space::S1.0).max(0.0) as usize;
    let r = (0..=steps).map(|i| r + i as f32 * space::S1.0).find(|&r| apart(r))?;
    let far = |reach: &dyn Fn(usize) -> f32| (0..widths.len()).map(reach).fold(r, f32::max);
    let around = Around { r, sides: far(&|i| place(r, i).0.abs() + widths[i] / 2.0), up: far(&|i| height / 2.0 - place(r, i).1), down: far(&|i| height / 2.0 + place(r, i).1) };
    (around.sides <= REACH).then_some(around)
}

/// A drag up or down turns the cap, the arrow keys step it, and a press on a name jumps there.
#[component]
pub fn SteppedKnob(props: SteppedKnobProps, cx: Scope<SteppedKnobEvent>) -> impl IntoElement {
    let at = linked_signal(move || props.value.get());
    let count = move || props.positions.with(Vec::len);
    let last = Prop::bind(move || count().saturating_sub(1) as f32);
    let dial = Dial::new(Prop::bind(move || at.get() as f32), Prop::from(0.0), last, Prop::from(1.0), dial::TRAVEL.0 / 2.0, true);
    let turn = dial.travel.interpolate(&[0.0, dial::TRAVEL.0 / 2.0], &[SWING, -SWING]);
    let name = move |i: usize| props.positions.with(|p| p.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let chosen = move || dial.shown() as usize;
    let pick = move |i: usize| {
        if i < count() {
            at.set(i as u32);
            cx.emit(SteppedKnobEvent::Change(i as u32));
        }
    };
    let side = move || face(props.size.get());
    let height = touch_height(NAME.line_height);
    let widths = computed(move || props.positions.with(|p| p.iter().map(|n| (measure(n, NAME) + (space::S1 + stroke::BORDER).0 * 2.0).ceil().max(touch_min().0)).collect::<Vec<_>>()));
    let bare = move || side().0 / 2.0 + (GAP + TICK).0;
    let around = computed(move || arrange(&widths.get(), height.0, bare().max(touch_min().0 / 2.0), bare() + GAP.0));
    let edge = move |pick: fn(Around) -> f32| around.get().map_or_else(bare, pick);
    let ticks = canvas(move || {
        let (mid, from) = (bare(), side().0 / 2.0 + GAP.0);
        let shown = if count() > TICKS { 0 } else { count() };
        (0..shown).fold(Painter::new().line_cap(LineCap::Butt), |p, i| {
            let (tone, weight) = if i == chosen() { (color::primary(), stroke::LINE) } else { (color::muted_foreground(), stroke::BORDER) };
            let ((x, y), (to_x, to_y)) = (spot(mid, from, degrees(i, count())), spot(mid, from + TICK.0, degrees(i, count())));
            p.stroke_color(paint(tone)).line_width(weight.0).begin_path().move_to(x, y).line_to(to_x, to_y).stroke()
        })
    })
    .absolute()
    .inset(space::S0);
    let filled = move || props.variant.get() == SteppedKnobVariant::Filled;
    let knob = view()
        .group()
        .absolute()
        .left(move || px(edge(|a| a.sides) - bare()))
        .top(move || px(edge(|a| a.up) - bare()))
        .size(move || px(bare() * 2.0))
        .min_w(touch_min())
        .items_center()
        .justify_center()
        .rounded(radius::FULL)
        .cursor(Cursor::NsResize)
        .on_pan_start(move |_: &PanEvent| dial.follow())
        .child(ticks)
        .child(cap(side, filled).child(pointer(&turn, filled)));
    let knob = dial.control(knob, props.label, Prop::from(false), move |v| name(v as usize).to_string(), move |v| pick(v as usize));
    let legend = move |i: usize| {
        let on = move || chosen() == i;
        let (y, x) = radians(degrees(i, count())).sin_cos();
        let word = move || {
            state_transition(nsh_base::button())
                .accessibility_label(move || Some(name(i)))
                .selected(move || on())
                .on_press(move || pick(i))
                .w_full()
                .h(height)
                .justify_center()
                .px(space::S1)
                .rounded(radius::SM)
                .border(stroke::BORDER)
                .border_color(AdaptiveColor::TRANSPARENT)
                .text_color(move || if on() { color::foreground() } else { color::muted_foreground() })
                .hover(|s| s.text_color(color::foreground))
                .focus_visible(ringed)
                .child(typeset(text(move || name(i)).whitespace_nowrap(), text::CAPTION).style_when(on, |s| s.font_weight(FontWeight(NAME.weight))).self_center())
        };
        let wide = move || widths.with(|w| w.get(i).copied().unwrap_or_default());
        // Laid out in place: a touch does not find a view a transform moves out of its parent.
        view()
            .absolute()
            .left(move || around.get().map_or(space::S0, |a| px(a.sides + x * (a.r + wide() / 2.0) - wide() / 2.0)))
            .top(move || around.get().map_or(space::S0, |a| px(a.up + y * (a.r + height.0 / 2.0) - height.0 / 2.0)))
            .w(move || px(wide()))
            .child(named(move || name(i), word))
    };
    let names = dynamic(move || around.with(Option::is_some).then(|| view().absolute().inset(space::S0).children((0..count()).map(legend))));
    let under = dynamic(move || around.with(Option::is_none).then(|| named(move || name(chosen()), move || typeset(text(move || name(chosen())).number_of_lines(1), text::LABEL).text_color(color::foreground))));
    // Hugs the knob in a column without leaving the middle of a row.
    view().items_start().child(
        view()
            .items_center()
            .gap(space::S2)
            .child(view().w(move || px(edge(|a| a.sides) * 2.0)).h(move || px(edge(|a| a.up) + edge(|a| a.down))).child(knob).child(names))
            .child(under),
    )
}
