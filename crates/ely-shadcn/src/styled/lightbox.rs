//! 0188 Lightbox: pictures one at a time over the whole screen, stepped by keys, arrows or the strip of thumbnails (reference image 10 photo plates, image 1 numbered callouts).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconButtonVariant, ImageVariant, icon_button, image,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{dialog::hatched, icon::IconGlyph, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`Lightbox`]; `ink` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LightboxVariant {
    /// An ink ground with bone type.
    #[default]
    Ink,
    /// The hatched ground of the dialogs.
    Hatch,
}

/// The props of [`Lightbox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LightboxProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The pictures: URLs, file paths or `asset:/` URIs.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// The caption of each picture, also what screen readers say for it.
    #[prop(default)]
    pub captions: Prop<Vec<SharedString>>,
    /// The picture shown first.
    #[prop(default)]
    pub current: Prop<u32>,
    /// What screen readers hear on the previous, next and close keys.
    #[prop(default)]
    pub controls: Prop<Vec<SharedString>>,
    /// The place readout; `{n}` and `{total}` fill in.
    #[prop(default)]
    pub counter: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LightboxVariant>,
}

/// What a [`Lightbox`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LightboxEvent {
    /// Another picture came up: its index.
    #[args(index)]
    Change(u32),
    /// The close key, Escape or the back button asked it to close.
    Close,
}

/// A lightbox: each picture slides in from the side it was stepped from; the strip's vermilion frame follows.
#[component]
pub fn Lightbox(props: LightboxProps, cx: Scope<LightboxEvent>) -> impl IntoElement {
    let hatch = move || props.variant.get() == LightboxVariant::Hatch;
    let at = signal(props.current.get_untracked() as usize);
    effect(move || at.set(props.current.get() as usize));
    let from = signal(0.0_f32);
    let total = move || props.images.with(Vec::len);
    let go = move |next: usize| {
        let here = at.get();
        if next == here || next >= total() {
            return;
        }
        from.set(if next > here { 1.0 } else { -1.0 });
        at.set(next);
        cx.emit(LightboxEvent::Change(next as u32));
    };
    let control = move |i: usize| props.controls.with(|c| c.get(i).cloned().unwrap_or_default());
    let caption = move |i: usize| props.captions.with(|c| c.get(i).cloned().unwrap_or_default());
    let ink = move || if hatch() { color::foreground() } else { color::background() };
    when(
        move || props.open.get(),
        move || {
            on_key("left", move |_| go(at.get().saturating_sub(1)));
            on_key("right", move |_| go(at.get() + 1));
            let thumb = move |i: usize| {
                let lit = animated_value(0.0);
                effect(move || animate(&lit, if at.get() == i { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
                state_transition(nsh_base::button())
                    .accessibility_label(move || Some(caption(i)))
                    .on_press(move || go(i))
                    .size(touch_height(size::CONTROL_LARGE))
                    .rounded(radius::SM)
                    .overflow_hidden()
                    .border(stroke::BORDER)
                    .border_color(move || if at.get() == i { color::primary() } else { AdaptiveColor::TRANSPARENT })
                    .bind_opacity(&lit.interpolate(&[0.0, 1.0], &[0.5, 1.0]))
                    .child(image().src(move || props.images.with(|s| s.get(i).cloned().unwrap_or_default())).ratio(1.0).variant(ImageVariant::Bleed))
            };
            let stage = dynamic(move || {
                let i = at.get();
                let slide = animated_value(0.0);
                if !reduce_motion() {
                    slide.keyframes([Keyframe::new(from.get_untracked() * space::S12.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
                }
                view()
                    .w_full()
                    .max_w(space::S16 * 12.0)
                    .gap(space::S2)
                    .bind_transform(TransformKind::TranslateX, &slide)
                    .child(image().src(props.images.with(|s| s.get(i).cloned().unwrap_or_default())).alt(caption(i)).variant(ImageVariant::Bleed))
                    .child(typeset(text(caption(i)), text::BODY).text_center().text_color(ink))
            });
            let layer = view()
                .flex_1()
                .bg(move || if hatch() { AdaptiveColor::TRANSPARENT } else { color::foreground() })
                .child(hatched().style_when(move || !hatch(), |s| s.hidden()))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .p(space::S2)
                        .child(typeset(text(move || props.counter.with(|c| c.replace("{n}", &(at.get() + 1).to_string()).replace("{total}", &total().to_string()))), text::LABEL).px(space::S2).text_color(ink))
                        .child(icon_button().glyph(IconGlyph::Close).label(Prop::bind(move || control(2))).variant(IconButtonVariant::Accent).on_press(move || cx.emit(LightboxEvent::Close))),
                )
                .child(
                    view()
                        .flex_1()
                        .flex_row()
                        .items_center()
                        .gap(space::S2)
                        .px(space::S2)
                        .child(view().rotate(Radians(std::f32::consts::PI)).child(icon_button().glyph(IconGlyph::ArrowRight).label(Prop::bind(move || control(0))).variant(IconButtonVariant::Floating).disabled(move || at.get() == 0).on_press(move || go(at.get().saturating_sub(1)))))
                        .child(view().flex_1().items_center().child(stage))
                        .child(icon_button().glyph(IconGlyph::ArrowRight).label(Prop::bind(move || control(1))).variant(IconButtonVariant::Floating).disabled(move || at.get() + 1 >= total()).on_press(move || go(at.get() + 1))),
                )
                .child(dynamic(move || view().flex_row().justify_center().gap(space::S2).p(space::S3).children((0..total()).map(thumb))));
            nsh_base::dialog()
                .label(move || caption(at.get()))
                .animation(move || if reduce_motion() { ModalAnimation::None } else { ModalAnimation::Fade })
                .on_cancel(move || cx.emit(LightboxEvent::Close))
                .child(layer)
        },
    )
}
