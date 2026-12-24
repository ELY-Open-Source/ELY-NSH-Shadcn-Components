//! 0235 Carousel: pictures side by side that snap into place one at a time, with their captions and the place among them.

use nsh_core::{TransformKind, element::linked_signal, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::spring,
    styled::{
        button::{ButtonVariant, face},
        icon::{IconGlyph, icon},
        image::{ImageVariant, image},
        look::{named, ringed, says},
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`Carousel`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CarouselVariant {
    /// One picture as wide as the carousel.
    #[default]
    Default,
    /// Narrower pictures, so that the next one shows at the side.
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
    /// Each picture's caption, in the same order.
    #[prop(default)]
    pub captions: Prop<Vec<SharedString>>,
    /// The index of the picture shown; the carousel keeps the one moved to until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// What screen readers call the previous button, the next button, and each picture's place: `{index}` of `{count}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CarouselVariant>,
}

/// What a [`Carousel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CarouselEvent {
    /// Another picture came to rest: its index.
    #[args(index)]
    Change(u32),
}

/// The share of the carousel's width a picture takes in the `peek` look.
const PEEK: f32 = 0.82;

/// The width over height of the pictures.
const RATIO: f32 = 16.0 / 9.0;

/// The gap between two bars.
const GAP: Points = space::S1;

/// The least width of a bar that takes presses where there is a pointer.
const BAR: f32 = space::S3.0;

/// A round button out of `control`, one of NSH's that move a carousel.
fn step<E: ComponentBuilder + ParentElement + Styled>(control: E, glyph: IconGlyph) -> E {
    let control = control.items_center().justify_center().size(touch_height(size::CONTROL_SMALL));
    face(control, || ButtonVariant::Outline).rounded(|| radius::FULL).child(icon().glyph(glyph).size(Size::Small))
}

/// A swipe, the wheel, the buttons, the bars and, with the focus in it, the arrow keys, Home and End move it.
#[component]
pub fn Carousel(props: CarouselProps, cx: Scope<CarouselEvent>) -> impl IntoElement {
    let at = linked_signal(move || props.value.get());
    let total = computed(move || props.images.with(Vec::len));
    let here = move || (at.get() as usize).min(total.get().saturating_sub(1));
    let peek = move || props.variant.get() == CarouselVariant::Peek;
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let caption = move |i: usize| props.captions.with(|c| c.get(i).cloned().unwrap_or_default());
    let place = move |i: usize| match name(2) {
        words if says(&words) => words.replace("{index}", &(i + 1).to_string()).replace("{count}", &total.get().to_string()),
        _ => format!("{} / {}", i + 1, total.get()),
    };
    // Shares of the width, never points measured from it, and no gap counts either: those would widen a parent that is as wide as its content.
    let slide = move |i: usize| {
        let words = dynamic(move || says(&caption(i)).then(|| typeset(text(move || caption(i)).number_of_lines(1), text::LABEL).text_color(color::foreground)));
        nsh_base::carousel_item()
            .accessibility_label(move || Some(SharedString::from([place(i), caption(i).to_string()].into_iter().filter(|p| says(p)).collect::<Vec<_>>().join(": "))))
            .w(move || relative(if peek() { PEEK } else { 1.0 }))
            .flex_shrink_0()
            .gap(space::S2)
            .child(
                view()
                    .rounded(radius::XL)
                    .overflow_hidden()
                    .border(stroke::BORDER)
                    .border_color(color::border)
                    .child(image().src(Prop::bind(move || props.images.with(|s| s.get(i).cloned().unwrap_or_default()))).ratio(RATIO).variant(ImageVariant::Bleed)),
            )
            .child(words)
    };
    let content = nsh_base::carousel_content()
        .w(space::S0)
        .min_w(relative(1.0))
        .gap(move || if peek() { space::S4 } else { space::S2 })
        .child(dynamic(move || (0..total.get()).map(slide).collect::<Vec<_>>()));
    let tall = touch_height(space::S4);
    let bars = move || {
        let ground = view().absolute().inset(space::S0).flex_row().items_center().gap(GAP).children((0..total.get()).map(|_| view().flex_1().h(space::S1).rounded(radius::FULL).bg(color::muted)));
        // NSH draws the bar of the picture shown behind what the items hold, so the others lie under all of them.
        let items = nsh_base::carousel_pagination()
            .flex_row()
            .gap(GAP)
            .indicator_style(move |s| s.top((tall - space::S1) / 2.0).h(space::S1).rounded(radius::FULL).bg(color::primary))
            .children((0..total.get()).map(|i| {
                nsh_base::carousel_pagination_item()
                    .index(i as u32)
                    .accessibility_label(move || Some(SharedString::from(place(i))))
                    .flex_1()
                    .h(tall)
                    .rounded(radius::SM)
                    .focus_visible(ringed)
            }));
        view().absolute().inset(space::S0).child(ground).child(items)
    };
    // Too many for a finger or a pointer to hit one: how far it is instead.
    let line = move || {
        let share = move || (here() + 1) as f32 / total.get().max(1) as f32;
        let filled = animated_value(untracked(share));
        effect(move || spring(&filled, share(), motion::GENTLE));
        view().h(space::S1).rounded(radius::FULL).overflow_hidden().bg(color::muted).child(view().size_full().origin_left().bg(color::primary).bind_transform(TransformKind::ScaleX, &filled))
    };
    let room = signal(f32::MAX);
    let fits = computed(move || (room.get() + GAP.0) / total.get().max(1) as f32 - GAP.0 >= touch_min().0.max(BAR));
    let foot = move || {
        view()
            .flex_row()
            .items_center()
            .gap(space::S3)
            .child(view().flex_1().h(tall).justify_center().on_layout(move |frame: &Bounds<Points>| room.set(frame.size.width.0)).child(dynamic(move || if fits.get() { bars().into_element() } else { line().into_element() })))
            .child(typeset(text(move || SharedString::from(format!("{} / {}", here() + 1, total.get()))).number_of_lines(1), text::BODY).tabular_nums().text_color(color::muted_foreground))
            .child(
                view()
                    .flex_row()
                    .gap(space::S2)
                    .child(named(move || name(0), move || step(nsh_base::carousel_previous().accessibility_label(move || Some(name(0))), IconGlyph::ChevronLeft)))
                    .child(named(move || name(1), move || step(nsh_base::carousel_next().accessibility_label(move || Some(name(1))), IconGlyph::ChevronRight))),
            )
    };
    nsh_base::carousel()
        .index(move || Some(here() as u32))
        .accessibility_label(move || Some(props.label.get()))
        .on_change(move |i: &u32| {
            at.set(*i);
            cx.emit(CarouselEvent::Change(*i));
        })
        .w_full()
        .min_w(space::S0)
        .gap(space::S3)
        .rounded(radius::XL)
        .focus_visible(ringed)
        .child(content)
        .child(when(move || total.get() > 1, foot))
}
