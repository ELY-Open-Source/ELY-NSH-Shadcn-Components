//! 0236 ImageGallery: thumbnails with their captions, each opening its picture over the whole screen.

use nsh_core::prelude::*;

use crate::{
    motion::control_transition,
    styled::{
        image::{ImageVariant, image},
        lightbox::lightbox,
        look::ringed,
        text::typeset,
    },
    tokens::{color, radius, space, stroke, text},
};

/// The look of an [`ImageGallery`]; `grid` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ImageGalleryVariant {
    /// Squares in as many columns as there is room for.
    #[default]
    Grid,
    /// One row of wider pictures that scrolls sideways.
    Strip,
}

/// The props of [`ImageGallery`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageGalleryProps {
    /// What screen readers call the gallery.
    pub label: Prop<SharedString>,
    /// The pictures: URLs, file paths or `asset:/` URIs.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// Each picture's caption, in the same order.
    #[prop(default)]
    pub captions: Prop<Vec<SharedString>>,
    /// What screen readers say: open, before a picture's caption, then the viewer's close, previous and next buttons.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ImageGalleryVariant>,
}

/// What an [`ImageGallery`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageGalleryEvent {
    /// A picture was opened: its index.
    #[args(index)]
    Open(u32),
}

/// The least width of a square of the grid, and the width of a picture of the strip.
const SQUARE: f32 = 2.0 * space::S16.0;
const WIDE: Points = px(3.0 * space::S16.0);

/// The width over height of a picture of the strip.
const RATIO: f32 = 4.0 / 3.0;

/// How much a picture grows under a pointer.
const ZOOM: f32 = 1.04;

/// A press, Return or Space opens a picture; the viewer gives the focus back to it as it closes.
#[component]
pub fn ImageGallery(props: ImageGalleryProps, cx: Scope<ImageGalleryEvent>) -> impl IntoElement {
    let (open, current) = (signal(false), signal(0_u32));
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let caption = move |i: usize| props.captions.with(|c| c.get(i).cloned().unwrap_or_default());
    let strip = move || props.variant.get() == ImageGalleryVariant::Strip;
    // A picture without a caption goes by its place, as in the lightbox.
    let called = move |i: usize| Some(caption(i)).filter(|c| !c.is_empty()).unwrap_or_else(|| SharedString::from(format!("{} / {}", i + 1, props.images.with(Vec::len))));
    let picture = move |i: usize| {
        let bitmap = image().src(Prop::bind(move || props.images.with(|s| s.get(i).cloned().unwrap_or_default()))).ratio(Prop::bind(move || if strip() { RATIO } else { 1.0 })).variant(ImageVariant::Bleed);
        nsh_base::button()
            .accessibility_label(move || Some(SharedString::from([name(0), called(i)].into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(": "))))
            .on_press(move || {
                current.set(i as u32);
                open.set(true);
                cx.emit(ImageGalleryEvent::Open(i as u32));
            })
            .group()
            .min_w(space::S0)
            .gap(space::S1_5)
            .rounded(radius::LG)
            .style_when(strip, |s| s.w(WIDE))
            .focus_visible(ringed)
            .child(
                view()
                    .rounded(radius::LG)
                    .overflow_hidden()
                    .border(stroke::BORDER)
                    .border_color(color::border)
                    .child(control_transition(view()).group_hover(|s| s.scale(ZOOM)).child(bitmap)),
            )
            .child(dynamic(move || (!caption(i).is_empty()).then(|| typeset(text(move || caption(i)).number_of_lines(1), text::CAPTION).text_color(color::muted_foreground))))
    };
    let count = computed(move || props.images.with(Vec::len));
    let pictures = dynamic(move || {
        let all = (0..count.get()).map(picture).collect::<Vec<_>>();
        if strip() {
            return scroll().horizontal().w_full().child(view().flex_row().gap(space::S3).children(all)).into_element();
        }
        // The columns share the width without anything being measured, so the pictures never widen what holds them.
        view().grid().grid_template_columns(format!("repeat(auto-fill, minmax({SQUARE}px, 1fr))")).gap(space::S3).children(all).into_element()
    });
    view().role(AccessibilityRole::List).label(props.label).w_full().min_w(space::S0).child(pictures).child(
        lightbox()
            .open(open)
            .images(props.images)
            .captions(props.captions)
            .current(current)
            .controls(Prop::bind(move || vec![name(2), name(3), name(1)]))
            .counter("{n} / {total}")
            .on_change(move |i: &u32| current.set(*i))
            .on_close(move || open.set(false)),
    )
}
