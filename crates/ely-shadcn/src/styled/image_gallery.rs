//! 0236 ImageGallery: numbered plates in a grid or a scrolling strip; under the pointer a plate's caption tag rises, a press opens it in the lightbox (reference image 10 photo plates, image 1 numbered callouts).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        image::{ImageVariant, image},
        lightbox::{LightboxVariant, lightbox},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of an [`ImageGallery`]; `grid` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ImageGalleryVariant {
    /// Square plates in rows: four on desktop, two on phones.
    #[default]
    Grid,
    /// One row of wide plates that scrolls sideways.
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
    /// Each picture's caption.
    #[prop(default)]
    pub captions: Prop<Vec<SharedString>>,
    /// What screen readers say: open, close, previous, next.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ImageGalleryVariant>,
}

/// What an [`ImageGallery`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageGalleryEvent {
    /// A plate was opened.
    #[args(index)]
    Open(u32),
}

/// Plates per row in the grid: desktop, phone.
const COLUMNS: (f32, f32) = (4.0, 2.0);

/// Plates a press, Enter or Space opens; the lightbox steps and closes on its own.
#[component]
pub fn ImageGallery(props: ImageGalleryProps, cx: Scope<ImageGalleryEvent>) -> impl IntoElement {
    let (open, current, wide) = (signal(false), signal(0_u32), signal(0.0_f32));
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let note = move |i: usize| props.captions.with(|c| c.get(i).cloned().unwrap_or_default());
    let strip = move || props.variant.get() == ImageGalleryVariant::Strip;
    let side = move || {
        if strip() {
            return space::S9 * 3.0;
        }
        let columns = if is_desktop() { COLUMNS.0 } else { COLUMNS.1 };
        px(((wide.get() - space::S2.0 * (columns - 1.0)) / columns).max(0.0))
    };
    let plate = move |i: usize| {
        let lift = animated_value(0.0);
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(SharedString::from(format!("{}: {}", name(0), note(i)))))
            .on_press(move || {
                current.set(i as u32);
                open.set(true);
                cx.emit(ImageGalleryEvent::Open(i as u32));
            })
            .on_mouse_enter(move |_: &MouseEvent| animate(&lift, 1.0, motion::FAST, motion::OUT))
            .on_mouse_leave(move |_: &MouseEvent| animate(&lift, 0.0, motion::FAST, motion::OUT))
            .w(side)
            .min_h(touch_height(space::S7))
            .relative()
            .rounded(radius::MICRO)
            .overflow_hidden()
            .border(stroke::HAIRLINE)
            .border_color(color::border)
            .hover(|s| s.border_color(color::foreground))
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(image().src(move || props.images.with(|s| s.get(i).cloned().unwrap_or_default())).alt(note(i)).ratio(if strip() { 4.0 / 3.0 } else { 1.0 }).variant(ImageVariant::Bleed))
            .child(typeset(text(format!("{:02}", i + 1)), text::MICRO).absolute().top(space::S1).left(space::S1).px(space::S1).bg(color::inverse).text_color(color::inverse_foreground))
            .child(
                typeset(text(note(i)), text::MICRO)
                    .absolute()
                    .left(space::S0)
                    .right(space::S0)
                    .bottom(space::S0)
                    .px(space::S1)
                    .py(space::S1)
                    .number_of_lines(1)
                    .bg(color::accent)
                    .text_color(color::accent_foreground)
                    .bind_opacity(&lift)
                    .bind_transform(TransformKind::TranslateY, &lift.interpolate(&[0.0, 1.0], &[space::S3.0, 0.0])),
            )
    };
    let plates = dynamic(move || {
        let row = view().flex_row().gap(space::S2).children((0..props.images.with(Vec::len)).map(plate).collect::<Vec<_>>());
        if strip() { scroll().horizontal().w_full().child(row).into_element() } else { row.flex_wrap().into_element() }
    });
    view()
        .accessible(true)
        .role(AccessibilityRole::List)
        .label(props.label)
        .w_full()
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(plates)
        .child(
            lightbox()
                .open(open)
                .images(props.images)
                .captions(props.captions)
                .current(current)
                .controls(Prop::bind(move || vec![name(2), name(3), name(1)]))
                .counter("{n} / {total}")
                .variant(LightboxVariant::Ink)
                .on_change(move |i: &u32| current.set(*i))
                .on_close(move || open.set(false)),
        )
}
