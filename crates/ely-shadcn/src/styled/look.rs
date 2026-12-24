//! The looks components share: focus ring, disabled state, surfaces, popups, menu rows, the modal scrim.

use nsh_core::{TransformKind, element::StyleRefinement, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, duration},
    tokens::{color, motion, opacity, radius, shadow, size, space, stroke, text},
};

/// How much smaller a popup starts and ends.
const AWAY: f32 = 0.95;

/// A part that takes no input, for NSH's parts that take classes.
pub(crate) fn faded() -> String {
    format!("disabled:opacity-{}", opacity::DISABLED * 100.0)
}

/// Theme colors of a list row by state, for the item classes of NSH's lists.
pub(crate) fn row_states() -> SharedString {
    format!("text-popover-foreground focus:bg-accent focus:text-accent-foreground {}", faded()).into()
}

/// The fill of a control that sits on the page: the page itself in light, a veil in dark.
pub(crate) fn raised() -> AdaptiveColor {
    AdaptiveColor { light: color::background().light, dark: color::field().dark }
}

/// A control with the keyboard focus: its border in the ring color inside a soft ring.
pub(crate) fn ringed(style: StyleRefinement) -> StyleRefinement {
    style.border_color(color::ring).ring(stroke::RING).ring_color(|| color::ring().opacity(opacity::RING))
}

/// A control whose value is wrong.
pub(crate) fn wrong(style: StyleRefinement) -> StyleRefinement {
    style.border_color(color::destructive).ring(stroke::RING).ring_color(|| AdaptiveColor { light: color::destructive().opacity(opacity::ERROR_RING).light, dark: color::destructive().opacity(opacity::ERROR_RING_DARK).dark })
}

/// A control that takes no input.
pub(crate) fn dimmed(style: StyleRefinement) -> StyleRefinement {
    style.opacity(opacity::DISABLED)
}

/// A card: its fill, text, border, corners and shadow.
pub(crate) fn card<E: Styled>(element: E) -> E {
    element
        .rounded(radius::XL)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(color::card)
        .text_color(color::card_foreground)
        .shadow(shadow::SM)
}

/// Changes of colors, opacity, shadow and transform over `BASE` along `OUT`.
fn entering(style: StyleRefinement) -> StyleRefinement {
    let Easing::Bezier(x1, y1, x2, y2) = motion::OUT else {
        unreachable!("motion::OUT is a cubic Bézier")
    };
    style.transition().duration(duration(motion::BASE)).ease_bezier(x1, y1, x2, y2)
}

/// A surface over the page that fades and grows in from its anchor; its rows stand 4 pt from its edge.
pub(crate) fn popup(style: StyleRefinement) -> StyleRefinement {
    entering(style)
        .origin_top()
        .p(space::S1)
        .rounded(radius::MD)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(color::popover)
        .text_color(color::popover_foreground)
        .shadow(shadow::MD)
        .overflow_hidden()
}

/// Where a popup starts and ends: clear, smaller, a step towards its anchor.
pub(crate) fn popup_away(style: StyleRefinement) -> StyleRefinement {
    style.opacity(0.0).scale(AWAY).translate_y(-space::S1)
}

/// A row of a menu or a list at `size`: 28, 32 or 36 pt, 44 pt on touch screens.
pub(crate) fn row(style: StyleRefinement, size: Size) -> StyleRefinement {
    let label = text::BODY;
    let height = match size {
        Size::Small => size::CONTROL_SMALL - space::S1,
        Size::Default => size::CONTROL_SMALL,
        Size::Large => size::CONTROL,
    };
    style
        .flex_row()
        .items_center()
        .gap(space::S2)
        .h(touch_height(height))
        .px(space::S2)
        .rounded(radius::SM)
        .font_family(label.font)
        .text_size(label.size)
        .line_height(label.line_height)
}

/// A group heading in a menu or a list.
pub(crate) fn heading(style: StyleRefinement) -> StyleRefinement {
    let caption = text::CAPTION;
    style
        .px(space::S2)
        .py(space::S1_5)
        .font_family(caption.font)
        .font_weight(FontWeight(text::LABEL.weight))
        .text_size(caption.size)
        .line_height(caption.line_height)
        .text_color(color::muted_foreground)
}

/// The scrim's fill, for the backdrops NSH draws itself.
pub(crate) fn scrim_style(style: StyleRefinement) -> StyleRefinement {
    style.bg(color::overlay)
}

/// The scrim under a modal, filling its parent; pointers only, as Escape closes the modal for keyboards and screen readers.
pub(crate) fn scrim() -> View {
    view().absolute().inset(space::S0).bg(color::overlay).focusable(false).accessibility_elements_hidden(true)
}

/// `element` fading and growing in over `BASE` as it is made.
pub(crate) fn appear(element: View) -> View {
    let shown = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
    animate(&shown, 1.0, motion::BASE, motion::OUT);
    element.bind_opacity(&shown).bind_transform(TransformKind::Scale, &shown.interpolate(&[0.0, 1.0], &[AWAY, 1.0]))
}

/// Turns `element` half a turn while `open`: a chevron over what it opens.
pub(crate) fn turn(element: View, open: Signal<bool>) -> View {
    let angle = animated_value(0.0);
    effect(move || animate(&angle, if open.get() { HALF_TURN } else { 0.0 }, motion::BASE, motion::OUT));
    element.bind_transform(TransformKind::Rotate, &angle)
}

/// Half a turn, in degrees.
const HALF_TURN: f32 = 180.0;

/// Whether `words` say something.
pub(crate) fn says(words: &str) -> bool {
    !words.trim().is_empty()
}

/// `name` while it says something, else the `other`.
pub(crate) fn either(name: SharedString, other: impl FnOnce() -> SharedString) -> SharedString {
    if says(&name) { name } else { other() }
}

/// The places of the `names` that say something.
pub(crate) fn told(names: Prop<Vec<SharedString>>) -> Memo<Vec<usize>> {
    computed(move || names.with(|n| (0..n.len()).filter(|i| says(&n[*i])).collect()))
}

/// Where among the `told` places `at` is, or the last one before it.
pub(crate) fn nearest(told: &[usize], at: usize) -> usize {
    told.partition_point(|&i| i <= at).saturating_sub(1)
}

/// The `names` that say something, each with its place among all.
pub(crate) fn choices(names: Prop<Vec<SharedString>>) -> Memo<Vec<(usize, SharedString)>> {
    computed(move || names.with(|n| n.iter().cloned().enumerate().filter(|(_, name)| says(name)).collect()))
}

/// `control` while `name` says something: a control without a name is not there.
pub(crate) fn named<E: IntoElement>(name: impl Fn() -> SharedString + 'static, control: impl Fn() -> E + 'static) -> AnyElement {
    when(move || says(&name()), control).into_element()
}
