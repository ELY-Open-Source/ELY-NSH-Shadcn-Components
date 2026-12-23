//! 0235 Carousel: slides that snap under a swipe, the wheel, the edge keys or the arrow keys; each slide's caption tag slides in as it lands, a counter and segment bars track the place (reference image 10 photo plates, image 2 LED rows).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        image::{ImageVariant, image},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`Carousel`]; `full` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CarouselVariant {
    /// One slide edge to edge.
    #[default]
    Full,
    /// The next slide peeks in at the side.
    Peek,
}

/// The props of [`Carousel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselProps {
    /// What screen readers call the carousel.
    pub label: Prop<SharedString>,
    /// The pictures: URLs, file paths or `asset:/` URIs.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// Each slide's caption.
    #[prop(default)]
    pub captions: Prop<Vec<SharedString>>,
    /// The slide shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// What screen readers say: previous, next, then each slide's place with `{index}` and `{count}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CarouselVariant>,
}

/// What a [`Carousel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CarouselEvent {
    /// Another slide came to rest.
    #[args(index)]
    Change(u32),
}

/// A peeking slide's share of the width.
const PEEK: f32 = 0.82;

/// NSH's carousel snaps, loops off and keys the slides; it follows `value` and reports where a swipe rests.
#[component]
pub fn Carousel(props: CarouselProps, cx: Scope<CarouselEvent>) -> impl IntoElement {
    let at = signal(props.value.get_untracked());
    effect(move || at.set(props.value.get()));
    let wide = signal(0.0_f32);
    let total = move || props.images.with(Vec::len);
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let note = move |i: usize| props.captions.with(|c| c.get(i).cloned().unwrap_or_default());
    let peek = move || props.variant.get() == CarouselVariant::Peek;
    let slide = move |i: usize| {
        let landed = animated_value(0.0);
        effect(move || animate(&landed, if at.get() as usize == i { 1.0 } else { 0.0 }, motion::SLOW, motion::OUT));
        nsh_base::carousel_item()
            .accessibility_label(move || Some(SharedString::from(format!("{}: {}", name(2).replace("{index}", &(i + 1).to_string()).replace("{count}", &total().to_string()), note(i)))))
            .w(move || px(if peek() { wide.get() * PEEK } else { wide.get() }))
            .relative()
            .rounded(radius::MICRO)
            .overflow_hidden()
            .bg(color::inverse)
            .child(image().src(move || props.images.with(|s| s.get(i).cloned().unwrap_or_default())).alt(note(i)).ratio(16.0 / 9.0).variant(ImageVariant::Bleed))
            .child(
                view()
                    .absolute()
                    .left(space::S3)
                    .bottom(space::S3)
                    .flex_row()
                    .items_center()
                    .bind_opacity(&landed)
                    .bind_transform(TransformKind::TranslateX, &landed.interpolate(&[0.0, 1.0], &[-space::S5.0, 0.0]))
                    .child(view().w(space::S1).h(space::S5).bg(color::inverse_accent))
                    .child(typeset(text(note(i)), text::LABEL).px(space::S2).py(space::S1).bg(color::inverse).text_color(color::inverse_foreground)),
            )
    };
    let arrow = |next: bool| view().rotate(Radians(if next { 0.0 } else { std::f32::consts::PI })).child(icon().glyph(IconGlyph::ArrowRight).size(Size::Small));
    let previous = state_transition(nsh_base::carousel_previous())
        .accessibility_label(move || Some(name(0)))
        .size(touch_height(space::S7))
        .items_center()
        .justify_center()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .text_color(color::foreground)
        .hover(|s| s.bg(color::foreground).text_color(color::background))
        .focus_visible(|s| s.border_color(color::ring))
        .child(arrow(false));
    let next = state_transition(nsh_base::carousel_next())
        .accessibility_label(move || Some(name(1)))
        .size(touch_height(space::S7))
        .items_center()
        .justify_center()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .text_color(color::foreground)
        .hover(|s| s.bg(color::foreground).text_color(color::background))
        .focus_visible(|s| s.border_color(color::ring))
        .child(arrow(true));
    let bars = nsh_base::carousel_pagination()
        .flex_1()
        .flex_row()
        .gap(stroke::BORDER)
        .indicator_style(|s| s.bg(color::accent).top(space::S0).bottom(space::S0))
        .child(dynamic(move || {
            (0..total())
                .map(|i| nsh_base::carousel_pagination_item().index(i as u32).accessibility_label(move || Some(SharedString::from(name(2).replace("{index}", &(i + 1).to_string()).replace("{count}", &total().to_string())))).flex_1().h(touch_height(space::S1)).justify_center().child(view().h(space::S1).bg(color::led_off)))
                .collect::<Vec<_>>()
        }));
    let content = nsh_base::carousel_content()
        .w_full()
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .gap(move || if peek() { space::S3 } else { space::S0 })
        .child(dynamic(move || (0..total()).map(slide).collect::<Vec<_>>()));
    nsh_base::carousel()
        .index(move || Some(at.get()))
        .accessibility_label(move || Some(props.label.get()))
        .on_change(move |i: &u32| {
            at.set(*i);
            cx.emit(CarouselEvent::Change(*i));
        })
        .w_full()
        .gap(space::S2)
        .child(content)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S3)
                .child(previous)
                .child(bars)
                .child(typeset(text(move || SharedString::from(format!("{:02} / {:02}", at.get() + 1, total()))), text::LABEL).text_color(color::foreground))
                .child(next),
        )
}
