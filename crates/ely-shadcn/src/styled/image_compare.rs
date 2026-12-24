//! 0238 ImageCompare: two pictures of one thing, a divider that shows more of one or of the other.

use nsh_base::{SliderThumbContext, SliderValue};
use nsh_core::{TransformKind, element::linked_signal, prelude::*};

use crate::{
    Size,
    motion::{animate, control_transition},
    styled::{
        icon::{IconGlyph, icon},
        image::{ImageVariant, image},
        look::{named, ringed, says},
        scrubber::within,
        text::typeset,
    },
    tokens::{TypeStyle, color, motion, radius, shadow, size, space, stroke, text},
};

/// The look of an [`ImageCompare`]; `wipe` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ImageCompareVariant {
    /// The first picture left of the divider, the second right of it.
    #[default]
    Wipe,
    /// The second picture fades in over the first as the handle goes right.
    Fade,
}

/// The props of [`ImageCompare`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageCompareProps {
    /// The first picture: a URL, a file path or an `asset:/` URI.
    pub before: Prop<SharedString>,
    /// The second picture.
    pub after: Prop<SharedString>,
    /// The name of the first picture, of the second, and what screen readers call the divider.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Where the divider stands, 0 to 1; it keeps where it was dragged until the app sets another.
    #[prop(default = 0.5)]
    pub value: Prop<f64>,
    /// The width of the pictures over their height.
    #[prop(default = 1.5)]
    pub ratio: Prop<f32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ImageCompareVariant>,
}

/// What an [`ImageCompare`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageCompareEvent {
    /// The divider moved: where it stands, 0 to 1.
    #[args(value)]
    Change(f64),
}

/// The least a key moves the divider.
const STEP: f64 = 0.01;

/// How close to its edge the divider hides the name of a picture that is all but gone.
const EDGE: f64 = 0.05;

/// Whether the name of picture `i` shows at `split`: that of the one all but gone does not. A fade starts at the first picture, a wipe at the second.
fn named_at(i: usize, split: f64, fade: bool) -> bool {
    if (i == 0) == fade { split < 1.0 - EDGE } else { split > EDGE }
}

/// The divider follows a drag; the arrow keys move it by a hundredth.
#[component]
pub fn ImageCompare(props: ImageCompareProps, cx: Scope<ImageCompareEvent>) -> impl IntoElement {
    let split = linked_signal(move || within(props.value.get(), 0.0, 1.0, 0.0));
    let wide = signal(0.0_f32);
    let fade = move || props.variant.get() == ImageCompareVariant::Fade;
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    // The first picture is cut by a view that slides over it while the picture inside slides back.
    let (cover, still, veil) = (animated_value(0.0), animated_value(0.0), animated_value(1.0));
    effect(move || {
        let share = split.get() as f32;
        let (off, seen) = if fade() { (0.0, 1.0 - share) } else { ((share - 1.0) * wide.get(), 1.0) };
        cover.set(off);
        still.set(-off);
        veil.set(seen);
    });
    let picture = move |src: Prop<SharedString>, i: usize| image().src(src).alt(Prop::bind(move || name(i))).ratio(props.ratio).variant(ImageVariant::Bleed);
    let tag = move |i: usize| {
        let shown = animated_value(1.0);
        effect(move || animate(&shown, if named_at(i, split.get(), fade()) { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
        dynamic(move || {
            says(&name(i)).then(|| {
                let words = typeset(text(move || name(i)).number_of_lines(1), TypeStyle { weight: text::LABEL.weight, ..text::CAPTION })
                    .max_w(relative(1.0))
                    .px(space::S2)
                    .py(space::S1)
                    .rounded(radius::MD)
                    .bg(color::overlay)
                    .text_color(color::stage_foreground);
                // Each keeps to its own half.
                view()
                    .absolute()
                    .top(space::S3)
                    .style_with(move |s| if i == 0 { s.left(space::S3).right(relative(0.5)).pr(space::S1).items_start() } else { s.left(relative(0.5)).right(space::S3).pl(space::S1).items_end() })
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true)
                    .bind_opacity(&shown)
                    .child(words)
            })
        })
    };
    let handle = move |_: &SliderThumbContext| {
        let arrow = |glyph: IconGlyph| icon().glyph(glyph).size(Size::Small).mx(-space::S0_5);
        let knob = view()
            .size(size::CONTROL)
            .flex_row()
            .items_center()
            .justify_center()
            .rounded(radius::FULL)
            .border(stroke::BORDER)
            .border_color(color::border)
            .bg(color::background)
            .text_color(color::foreground)
            .shadow(shadow::MD)
            .group_focus_visible(ringed)
            .child(arrow(IconGlyph::ChevronLeft))
            .child(arrow(IconGlyph::ChevronRight));
        view()
            .size_full()
            .items_center()
            .justify_center()
            .child(view().absolute().top(space::S0).bottom(space::S0).w(stroke::LINE).bg(color::stage_foreground).shadow(shadow::MD).style_when(fade, |s| s.hidden()))
            .child(control_transition(knob))
    };
    let divider = move || nsh_base::slider()
        .value(move || Some(SliderValue::Single(split.get())))
        .min(0.0)
        .max(1.0)
        .step(STEP)
        .accessibility_label(move || Some(name(2)))
        .on_change(move |next: &SliderValue| {
            split.set(next.end());
            cx.emit(ImageCompareEvent::Change(next.end()));
        })
        .absolute()
        .inset(space::S0)
        .track_style(|s| s.size_full())
        .thumb_style(|s| s.w(space::S12).h_full())
        .render_thumb(handle);
    view()
        .relative()
        .w_full()
        .rounded(radius::XL)
        .overflow_hidden()
        .border(stroke::BORDER)
        .border_color(color::border)
        .on_layout(move |frame: &Bounds<Points>| wide.set(frame.size.width.0 - stroke::BORDER.0 * 2.0))
        .child(picture(props.after, 1))
        .child(
            view()
                .absolute()
                .inset(space::S0)
                .overflow_hidden()
                .pointer_events(PointerEvents::None)
                .bind_opacity(&veil)
                .bind_transform(TransformKind::TranslateX, &cover)
                .child(view().size_full().bind_transform(TransformKind::TranslateX, &still).child(picture(props.before, 0))),
        )
        .child(tag(0))
        .child(tag(1))
        .child(named(move || name(2), divider))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_name_of_the_picture_shown_is_there_at_each_end() {
        // A fade shows the first at 0, a wipe the second.
        for (split, fade, first) in [(0.0, true, true), (1.0, true, false), (0.0, false, false), (1.0, false, true)] {
            assert_eq!((named_at(0, split, fade), named_at(1, split, fade)), (first, !first), "{split} {fade}");
        }
        assert!([true, false].iter().all(|fade| named_at(0, 0.5, *fade) && named_at(1, 0.5, *fade)));
    }
}
