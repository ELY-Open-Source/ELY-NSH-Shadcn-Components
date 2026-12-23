//! 0238 ImageCompare: two pictures under one divider; dragging it wipes from one to the other on the compositor, or fades one into the other, the tags fading with their side (reference image 10 photo plates, image 8 grid rules).

use nsh_base::{SliderThumbContext, SliderValue};
use nsh_core::{PointerEvents, TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        icon::{IconGlyph, icon},
        image::{ImageVariant, image},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of an [`ImageCompare`]; `wipe` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ImageCompareVariant {
    /// The before picture left of the divider, the after one right of it.
    #[default]
    Wipe,
    /// The before picture fades into the after one as the handle moves right.
    Fade,
}

/// The props of [`ImageCompare`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageCompareProps {
    /// The picture before: a URL, a file path or an `asset:/` URI.
    pub before: Prop<SharedString>,
    /// The picture after.
    pub after: Prop<SharedString>,
    /// The tags and what screen readers call the divider: before, after, divider.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Where the divider stands, 0 to 1.
    #[prop(default = 0.5)]
    pub value: Prop<f64>,
    /// Width over height.
    #[prop(default = 1.5)]
    pub ratio: Prop<f32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ImageCompareVariant>,
}

/// What an [`ImageCompare`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageCompareEvent {
    /// The divider moved.
    #[args(value)]
    Change(f64),
}

/// The divider follows a drag natively and steps a hundredth per arrow key; the wipe moves two transforms, never the layout.
#[component]
pub fn ImageCompare(props: ImageCompareProps, cx: Scope<ImageCompareEvent>) -> impl IntoElement {
    let split = signal(props.value.get_untracked().clamp(0.0, 1.0));
    effect(move || split.set(props.value.get().clamp(0.0, 1.0)));
    let wide = signal(0.0_f32);
    let fade = move || props.variant.get() == ImageCompareVariant::Fade;
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let (outer, inner, veil) = (animated_value(0.0), animated_value(0.0), animated_value(1.0));
    effect(move || {
        let (v, w) = (split.get() as f32, wide.get());
        let (clip, cover) = if fade() { (0.0, 1.0 - v) } else { ((v - 1.0) * w, 1.0) };
        outer.set(clip);
        inner.set(-clip);
        animate(&veil, cover, motion::FAST, motion::LINEAR);
    });
    let picture = move |src: Prop<SharedString>, alt: usize| image().src(src).alt(move || name(alt)).ratio(props.ratio).variant(ImageVariant::Bleed);
    let tag = move |i: usize, right: bool| {
        let seen = move || if right { split.get() < 0.95 } else { split.get() > 0.05 };
        let shown = animated_value(1.0);
        effect(move || animate(&shown, if seen() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
        view()
            .absolute()
            .top(space::S2)
            .style_when(move || right, |s| s.right(space::S2))
            .style_when(move || !right, |s| s.left(space::S2))
            .bind_opacity(&shown)
            .pointer_events(PointerEvents::None)
            .child(typeset(text(move || name(i)), text::LABEL).px(space::S2).py(space::S1).bg(color::inverse).text_color(color::inverse_foreground))
    };
    let divider = nsh_base::slider()
        .value(move || Some(SliderValue::Single(split.get())))
        .min(0.0)
        .max(1.0)
        .step(0.01)
        .accessibility_label(move || Some(name(2)))
        .on_change(move |next: &SliderValue| {
            split.set(next.end());
            cx.emit(ImageCompareEvent::Change(next.end()));
        })
        .absolute()
        .inset(space::S0)
        .track_style(|s| s.size_full())
        .indicator_style(|s| s.size_full().bg(AdaptiveColor::TRANSPARENT))
        .range_style(|s| s.bg(AdaptiveColor::TRANSPARENT))
        .thumb_style(|s| s.w(space::S8).h_full().items_center().justify_center())
        .render_thumb(move |_: &SliderThumbContext| {
            view()
                .size_full()
                .items_center()
                .justify_center()
                .child(view().absolute().top(space::S0).bottom(space::S0).w(stroke::BORDER).bg(color::inverse_foreground).style_when(fade, |s| s.hidden()))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .size(space::S7)
                        .justify_center()
                        .rounded(radius::PILL)
                        .bg(color::accent)
                        .text_color(color::accent_foreground)
                        .child(view().rotate(Radians(std::f32::consts::PI)).child(icon().glyph(IconGlyph::Play).size(Size::Small)))
                        .child(icon().glyph(IconGlyph::Play).size(Size::Small)),
                )
        });
    view()
        .relative()
        .w_full()
        .rounded(radius::MICRO)
        .overflow_hidden()
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(picture(props.after, 1))
        .child(
            view()
                .absolute()
                .inset(space::S0)
                .overflow_hidden()
                .bind_transform(TransformKind::TranslateX, &outer)
                .bind_opacity(&veil)
                .pointer_events(PointerEvents::None)
                .child(view().size_full().bind_transform(TransformKind::TranslateX, &inner).child(picture(props.before, 0))),
        )
        .child(tag(0, false))
        .child(tag(1, true))
        .child(divider)
}
