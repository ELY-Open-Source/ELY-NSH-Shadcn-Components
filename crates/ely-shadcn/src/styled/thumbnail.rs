//! 0093 Thumbnail: a small picture with its name and length; choosing it snaps a vermilion reticle onto it, the film look runs sprocket holes along it (reference image 7 order book cells, image 4 tape counters).

use nsh_core::{ResizeMode, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{TypeStyle, color, motion, radius, space, stroke, text},
};

/// The look of a [`Thumbnail`]; `frame` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ThumbnailVariant {
    /// Hairline frame, name under it.
    #[default]
    Frame,
    /// Ink film strip with sprocket holes above and below.
    Film,
}

/// The props of [`Thumbnail`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ThumbnailProps {
    /// The picture.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The name, shown upper case.
    pub label: Prop<SharedString>,
    /// The length in its corner; empty shows none.
    #[prop(default)]
    pub duration: Prop<SharedString>,
    /// Chosen.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// What screen readers hear while chosen: `{label}` is the name.
    #[prop(default)]
    pub announce: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ThumbnailVariant>,
    /// The width: 96, 72 or 128 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`Thumbnail`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ThumbnailEvent {
    /// It was pressed.
    Press,
}

/// The width and name type at `size`.
fn metrics(size: Size) -> (Points, TypeStyle) {
    match size {
        Size::Small => (space::S9 + space::S2, text::MICRO),
        Size::Default => (space::S9 + space::S6, text::LABEL),
        Size::Large => (space::S9 * 2.0, text::LABEL),
    }
}

/// A thumbnail; the reticle snaps in over `BASE`, hover lifts the picture over `FAST`.
#[component]
pub fn Thumbnail(props: ThumbnailProps, cx: Scope<ThumbnailEvent>) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let film = move || variant.get() == ThumbnailVariant::Film;
    let (reticle, zoom) = (animated_value(if props.selected.get_untracked() { 1.0 } else { 0.0 }), animated_value(1.0));
    effect(move || animate(&reticle, if props.selected.get() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let holes = move || {
        view().flex_row().justify_between().px(space::S1).py(stroke::BORDER).children((0..6).map(|_| view().w(space::S1 + stroke::BORDER).h(space::S1).rounded(stroke::HAIRLINE).bg(color::inverse_line)).collect::<Vec<_>>())
    };
    let shown = computed(move || !props.src.with(|s| s.is_empty()));
    let picture = view()
        .relative()
        .w_full()
        .aspect_ratio(4.0 / 3.0)
        .overflow_hidden()
        .bg(color::muted)
        .child(dynamic(move || shown.get().then(|| nsh_core::element::image(move || nsh_core::element::ImageSrc::from(props.src.get())).absolute().inset(space::S0).object_fit(ResizeMode::Cover).fade_duration(motion::SLOW).bind_transform(TransformKind::Scale, &zoom).on_error(move |message: &str| log::error!("thumbnail {} failed: {message}", props.src.get_untracked())))))
        .child(dynamic(move || (!props.duration.with(|d| d.is_empty())).then(|| typeset(text(props.duration), text::MICRO).absolute().right(space::S1).bottom(space::S1).px(space::S1).bg(color::foreground).text_color(color::background))))
        .child(
            view()
                .absolute()
                .inset(space::S0)
                .border(stroke::BORDER)
                .border_color(color::accent)
                .bind_opacity(&reticle)
                .bind_transform(TransformKind::Scale, &reticle.interpolate(&[0.0, 1.0], &[1.12, 1.0])),
        );
    state_transition(nsh_base::button())
        .accessibility_label(move || Some(if props.selected.get() { SharedString::from(props.announce.with(|a| a.replace("{label}", &props.label.get()))) } else { props.label.get() }))
        .on_press(move || cx.emit(ThumbnailEvent::Press))
        .on_mouse_enter(move |_: &MouseEvent| animate(&zoom, 1.06, motion::FAST, motion::OUT))
        .on_mouse_leave(move |_: &MouseEvent| animate(&zoom, 1.0, motion::FAST, motion::OUT))
        .hit_slop(move || touch_slop(nsh_core::Size::new(metrics(size.get()).0, metrics(size.get()).0)))
        .w(move || metrics(size.get()).0)
        .gap(space::S1)
        .p(move || if film() { space::S0 } else { stroke::HAIRLINE })
        .rounded(radius::KEY)
        .border(stroke::HAIRLINE)
        .border_color(move || if props.selected.get() { color::accent() } else { color::foreground() })
        .bg(move || if film() { color::inverse() } else { color::card() })
        .focus_visible(|s| s.border_color(color::ring))
        .child(dynamic(move || film().then(holes)))
        .child(picture)
        .child(dynamic(move || film().then(holes)))
        .child(dynamic(move || typeset(text(props.label).number_of_lines(1), metrics(size.get()).1).uppercase().px(space::S1).pb(space::S1).text_color(move || if film() { color::inverse_foreground() } else { color::foreground() })))
}
