//! 0253 ImageUploader: an empty hatched frame takes a picture; while it uploads a veil lifts off the picture from the bottom with a scan rule at its edge, the finish flashes the frame, hover raises the replace bar (reference image 10 photo plates, image 9 hatched fields, image 1 registration marks).

use nsh_core::{PointerEvents, TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        button::{ButtonVariant, button},
        icon::{IconGlyph, icon},
        icon_button::{IconButtonVariant, icon_button},
        image::{ImageVariant, image},
        text::typeset,
    },
    tokens::{color, motion, space, stroke, text},
};

/// The shape of an [`ImageUploader`]; `square` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ImageUploaderVariant {
    /// One to one, for avatars and part shots.
    #[default]
    Square,
    /// Sixteen to nine, for banners.
    Wide,
}

/// The props of [`ImageUploader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageUploaderProps {
    /// The field's name over the frame.
    pub label: Prop<SharedString>,
    /// The picture; none leaves the frame empty.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The share uploaded, 0 to 1; none when nothing uploads.
    #[prop(default)]
    pub progress: Prop<Option<f64>>,
    /// The upload key, replace, remove, the hint, the picture's description and the upload line, in that order.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The shape.
    #[prop(default)]
    pub variant: Prop<ImageUploaderVariant>,
}

/// What an [`ImageUploader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageUploaderEvent {
    /// The upload or replace key was pressed: the app shows the system's picker.
    Choose,
    /// The remove key was pressed.
    Remove,
    /// Files were dropped on the frame: `file:` URLs, or names on the web.
    #[args(files)]
    Drop(Vec<SharedString>),
}

/// A frame the app fills; its keys and drops ask the app for a picture.
#[component]
pub fn ImageUploader(props: ImageUploaderProps, cx: Scope<ImageUploaderEvent>) -> impl IntoElement {
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let ratio = move || if props.variant.get() == ImageUploaderVariant::Wide { 16.0 / 9.0 } else { 1.0 };
    let filled = move || props.src.with(|s| !s.is_empty());
    let sending = move || props.progress.get().is_some_and(|p| p < 1.0);
    let share = move || props.progress.get().unwrap_or(1.0).clamp(0.0, 1.0);
    let (veil, flash, bar, scan) = (animated_value(0.0), animated_value(0.0), animated_value(0.0), animated_value(0.0));
    let hovered = signal(false);
    effect(move || animate(&veil, if sending() { (1.0 - share()) as f32 } else { 0.0 }, motion::SLOW, motion::OUT));
    effect(move || {
        let done = props.progress.get().is_some_and(|p| p >= 1.0);
        if done {
            flash.keyframes([Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::EMPHASIS).easing(motion::OUT));
        }
    });
    effect(move || {
        if sending() && !reduce_motion() {
            scan.keyframes([Keyframe::new(0.2), Keyframe::new(1.0), Keyframe::new(0.2)], KeyframeTiming::new(motion::PULSE).infinite());
        } else {
            scan.set(0.0);
        }
    });
    effect(move || animate(&bar, if hovered.get() || !is_desktop() { 0.0 } else { space::S12.0 }, motion::BASE, motion::OUT));
    let empty = view()
        .absolute()
        .inset(space::S0)
        .items_center()
        .justify_center()
        .gap(space::S2)
        .p(space::S3)
        .style_when(move || filled(), |s| s.hidden())
        .child(view().absolute().inset(space::S0).pointer_events(PointerEvents::None).child(view().absolute().inset(space::S0).bg(color::muted)))
        .child(view().p(space::S2).bg(color::background).border(stroke::BORDER).border_color(color::foreground).child(icon().glyph(IconGlyph::Upload).size(Size::Large)))
        .child(button().label(Prop::bind(move || name(0))).variant(ButtonVariant::Default).size(Size::Small).on_press(move || cx.emit(ImageUploaderEvent::Choose)))
        .child(view().px(space::S1).bg(color::background).child(typeset(text(move || name(3)), text::CAPTION).text_color(color::muted_foreground)));
    let lift = view()
        .absolute()
        .inset(space::S0)
        .pointer_events(PointerEvents::None)
        .origin_top()
        .bind_transform(TransformKind::ScaleY, &veil)
        .bg(color::background)
        .opacity(0.72)
        .child(view().absolute().left(space::S0).right(space::S0).bottom(space::S0).h(stroke::BORDER).bg(color::primary).bind_opacity(&scan));
    let readout = view()
        .absolute()
        .left(space::S2)
        .top(space::S2)
        .px(space::S1)
        .bg(color::card)
        .pointer_events(PointerEvents::None)
        .flex_row()
        .gap(space::S2)
        .style_when(move || !sending(), |s| s.hidden())
        .child(typeset(text(move || name(5)), text::CAPTION).text_color(color::card_foreground))
        .child(typeset(text(move || SharedString::from(format!("{:03.0}%", share() * 100.0))), text::CAPTION).text_color(color::primary));
    let keys = view()
        .absolute()
        .left(space::S0)
        .right(space::S0)
        .bottom(space::S0)
        .flex_row()
        .justify_between()
        .items_center()
        .p(space::S2)
        .bg(color::card)
        .bind_transform(TransformKind::TranslateY, &bar)
        .style_when(move || !filled() || sending(), |s| s.hidden())
        .child(button().label(Prop::bind(move || name(1))).variant(ButtonVariant::Default).size(Size::Small).on_press(move || cx.emit(ImageUploaderEvent::Choose)))
        .child(icon_button().glyph(IconGlyph::Trash).label(Prop::bind(move || name(2))).variant(IconButtonVariant::Close).size(Size::Small).on_press(move || cx.emit(ImageUploaderEvent::Remove)));
    let frame = view()
        .relative()
        .w_full()
        .aspect_ratio(move || ratio())
        .overflow_hidden()
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::muted)
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_file_drop(move |e: &FileDropEvent| {
            let files: Vec<SharedString> = if e.uris.is_empty() { e.files.iter().map(|f| SharedString::from(f.name.clone())).collect() } else { e.uris.iter().cloned().map(SharedString::from).collect() };
            if !files.is_empty() {
                cx.emit(ImageUploaderEvent::Drop(files));
            }
        })
        .child(when(move || filled(), move || image().src(props.src).alt(Prop::bind(move || name(4))).ratio(Prop::bind(move || ratio())).variant(ImageVariant::Bleed)))
        .child(empty)
        .child(lift)
        .child(readout)
        .child(keys)
        .child(view().absolute().inset(space::S0).pointer_events(PointerEvents::None).border(stroke::BORDER).border_color(color::primary).bind_opacity(&flash));
    view()
        .gap(space::S2)
        .child(typeset(text(props.label), text::LABEL).text_color(color::foreground))
        .child(frame)
}
