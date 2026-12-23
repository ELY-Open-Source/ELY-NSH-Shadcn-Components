//! 0093 Thumbnail: a small picture to choose, with its name and length; the chosen one has a primary border and a check.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    motion::{spring, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        image::{ImageVariant, image},
        look::ringed,
        qr_code::{dark, light},
        text::typeset,
    },
    tokens::{TypeStyle, color, motion, opacity, radius, space, stroke, text},
};

/// The look of a [`Thumbnail`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ThumbnailVariant {
    /// The name under the picture.
    #[default]
    Default,
    /// The name over the foot of the picture.
    Overlay,
}

/// The props of [`Thumbnail`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ThumbnailProps {
    /// The picture; empty shows a placeholder.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The name; screen readers hear it.
    pub label: Prop<SharedString>,
    /// The length over the picture, as written; empty shows none.
    #[prop(default)]
    pub duration: Prop<SharedString>,
    /// The chosen one; the app sets it on `press`.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// What screen readers hear while it is chosen: `{label}` is the name; empty reads the name.
    #[prop(default)]
    pub announce: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ThumbnailVariant>,
    /// The width: 72, 96 or 128 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`Thumbnail`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ThumbnailEvent {
    /// It was pressed.
    Press,
}

/// The picture's width over its height.
const RATIO: f32 = 4.0 / 3.0;

/// The type of a name over its picture, and under a small one.
const CAPTION: TypeStyle = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };

/// The width and the type of the name under the picture at `size`.
fn metrics(size: Size) -> (Points, TypeStyle) {
    match size {
        Size::Small => (space::S16 + space::S2, CAPTION),
        Size::Default => (space::S16 + space::S8, CAPTION),
        Size::Large => (space::S16 * 2.0, text::LABEL),
    }
}

/// A picture that takes presses; the check springs in as it is chosen.
#[component]
pub fn Thumbnail(props: ThumbnailProps, cx: Scope<ThumbnailEvent>) -> impl IntoElement {
    let (size, selected) = (props.size, props.selected);
    let over = move || props.variant.get() == ThumbnailVariant::Overlay;
    let timed = move || props.duration.with(|d| !d.is_empty());
    let chosen = animated_value(if selected.get_untracked() { 1.0 } else { 0.0 });
    effect(move || spring(&chosen, if selected.get() { 1.0 } else { 0.0 }, motion::SNAP));
    let name = move || dynamic(move || typeset(text(props.label).number_of_lines(1), if over() { CAPTION } else { metrics(size.get()).1 }));
    let length = move || {
        view()
            .absolute()
            .px(space::S1)
            .rounded(radius::SM)
            .bg(color::background)
            .style_when(over, |s| s.left(space::S1).top(space::S1))
            .style_when(move || !over(), |s| s.right(space::S1).bottom(space::S1))
            .child(typeset(text(props.duration).number_of_lines(1), text::CAPTION).tabular_nums().text_color(color::foreground))
    };
    let foot = move || {
        view()
            .absolute()
            .left(space::S0)
            .right(space::S0)
            .bottom(space::S0)
            .px(space::S2)
            .pt(space::S6)
            .pb(space::S1)
            .bg_linear_to_t()
            .gradient_from(|| dark().opacity(opacity::HOVER))
            .gradient_to(AdaptiveColor::TRANSPARENT)
            .text_color(light)
            .child(name())
    };
    let check = view()
        .absolute()
        .top(space::S1_5)
        .right(space::S1_5)
        .size(space::S5)
        .items_center()
        .justify_center()
        .rounded(radius::FULL)
        .ring(stroke::LINE)
        .ring_color(color::background)
        .bg(color::primary)
        .text_color(color::primary_foreground)
        .bind_opacity(&chosen)
        .bind_transform(TransformKind::Scale, &chosen)
        .child(icon().glyph(IconGlyph::Check).size(Size::Small));
    let picture = view()
        .relative()
        .w_full()
        .overflow_hidden()
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::border)
        .group_hover(|s| s.border_color(color::muted_foreground))
        .style_when(move || selected.get(), |s| s.border_color(color::primary).ring(stroke::BORDER).ring_color(color::primary))
        .group_focus_visible(ringed)
        .child(image().src(props.src).ratio(RATIO).variant(ImageVariant::Bleed))
        .child(when(over, foot))
        .child(when(timed, length))
        .child(check);
    nsh_base::button()
        .selected(selected)
        .accessibility_label(move || {
            let announced = selected.get() && props.announce.with(|a| !a.is_empty());
            Some(if announced { SharedString::from(props.announce.with(|a| a.replace("{label}", &props.label.get()))) } else { props.label.get() })
        })
        .on_press(move || cx.emit(ThumbnailEvent::Press))
        .hit_slop(move || touch_slop(nsh_core::Size::new(metrics(size.get()).0, metrics(size.get()).0 / RATIO)))
        .group()
        .w(move || metrics(size.get()).0)
        .gap(space::S1_5)
        .text_color(color::foreground)
        .child(state_transition(picture))
        .child(when(move || !over(), name))
}
