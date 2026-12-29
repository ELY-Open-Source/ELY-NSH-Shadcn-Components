//! 0188 Lightbox: pictures one at a time over the whole screen, with their captions and a strip of thumbnails.

use nsh_core::{ResizeMode, RevealOptions, TransformKind, element::linked_signal, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, live_slop},
    motion::{animate, duration, state_transition},
    styled::{
        alert_dialog::Passage,
        icon::{IconGlyph, icon},
        image::{ImageVariant, image},
        look::{named, ringed, says},
        text::typeset,
    },
    tokens::{color, motion, opacity, radius, size, space, stroke, text},
};

/// The look of a [`Lightbox`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LightboxVariant {
    /// On black, in light and dark alike.
    #[default]
    Default,
    /// Over the page, blurred behind.
    Blur,
}

/// The props of [`Lightbox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LightboxProps {
    /// Shown while true; the app sets it to false on `close`.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The pictures: URLs, file paths or `asset:/` URIs.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// Each picture's caption, in the same order; screen readers say it for the picture.
    #[prop(default)]
    pub captions: Prop<Vec<SharedString>>,
    /// The index of the picture it opens at.
    #[prop(default)]
    pub current: Prop<u32>,
    /// What screen readers call the previous, the next and the close button.
    #[prop(default)]
    pub controls: Prop<Vec<SharedString>>,
    /// The place among the pictures: `{n}` of `{total}`.
    #[prop(default)]
    pub counter: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LightboxVariant>,
}

/// What a [`Lightbox`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LightboxEvent {
    /// Another picture shows: its index.
    #[args(index)]
    Change(u32),
    /// The close button, Escape, the back button or a press beside the picture asked it to close.
    Close,
}

/// A round button in the color `ink` that takes a tint of it under a pointer, for a ground of its own.
pub(crate) fn round_button(glyph: impl Fn() -> IconGlyph + 'static, label: Prop<SharedString>, ink: impl Fn() -> AdaptiveColor + Copy + 'static, disabled: Prop<bool>) -> nsh_base::ButtonElement {
    let button = nsh_base::button()
        .disabled(disabled)
        .accessibility_label(move || Some(label.get()))
        .hit_slop(move || live_slop(disabled.get(), nsh_core::Size::new(size::CONTROL, size::CONTROL)))
        .items_center()
        .justify_center()
        .size(size::CONTROL)
        .rounded(radius::FULL)
        .text_color(ink)
        .hover(move |s| s.bg(move || ink().opacity(opacity::TINT)))
        .focus_visible(move |s| ringed(s).ring_color(ink))
        .disabled_style(|s| s.opacity(opacity::DISABLED))
        .child(icon().glyph(glyph));
    state_transition(button)
}

/// The width over height of a picture until it has loaded.
const RATIO: f32 = 1.5;

/// A modal; the arrow keys step, and each picture comes in from the side it was stepped to.
#[component]
pub fn Lightbox(props: LightboxProps, cx: Scope<LightboxEvent>) -> impl IntoElement {
    let blur = move || props.variant.get() == LightboxVariant::Blur;
    let ink = move || if blur() { color::foreground() } else { color::stage_foreground() };
    let passage = Passage::new(props.open);
    let asked = linked_signal(move || props.current.get() as usize);
    let from = signal(0.0_f32);
    let total = computed(move || props.images.with(Vec::len));
    let at = computed(move || asked.get().min(total.get().saturating_sub(1)));
    // Each opening starts at the app's picture.
    effect(move || {
        if props.open.get() {
            untracked(|| {
                from.set(0.0);
                asked.set(props.current.get() as usize);
            });
        }
    });
    let go = move |next: Option<usize>| {
        let here = at.get_untracked();
        let Some(next) = next.filter(|n| *n != here && *n < total.get_untracked() && props.open.get_untracked()) else { return };
        from.set(if next > here { 1.0 } else { -1.0 });
        asked.set(next);
        cx.emit(LightboxEvent::Change(next as u32));
    };
    let close = move || {
        if props.open.get_untracked() {
            cx.emit(LightboxEvent::Close);
        }
    };
    let back = move || go(at.get_untracked().checked_sub(1));
    let on = move || go(Some(at.get_untracked() + 1));
    let control = move |i: usize| Prop::bind(move || props.controls.with(|c| c.get(i).cloned().unwrap_or_default()));
    let caption = move |i: usize| props.captions.with(|c| c.get(i).cloned().unwrap_or_default());
    let source = move |i: usize| props.images.with(|s| s.get(i).cloned().unwrap_or_default());
    let content = move || {
        on_key("left", move |_| back());
        on_key("right", move |_| on());
        let ground = view()
            .absolute()
            .inset(space::S0)
            .bg(move || if blur() { color::background().opacity(opacity::HOVER) } else { color::stage() })
            .style_when(blur, |s| s.backdrop_blur(space::S4))
            .focusable(false)
            .accessibility_elements_hidden(true)
            .on_press(close);
        let count = move |i: usize| SharedString::from(props.counter.with(|c| c.replace("{n}", &(i + 1).to_string()).replace("{total}", &total.get().to_string())));
        // A picture without a caption goes by its place.
        let called = move |i: usize| [caption(i), count(i)].into_iter().find(|n| says(n)).unwrap_or_else(|| SharedString::from(format!("{} / {}", i + 1, total.get())));
        let bar = view()
            .flex_row()
            .items_center()
            .justify_between()
            .px(space::S4)
            .pt_safe_area_plus(space::S3)
            .pointer_events(PointerEvents::BoxNone)
            .child(view().flex_1().pointer_events(PointerEvents::None).child(when(move || says(&count(at.get())), move || typeset(text(move || count(at.get())).number_of_lines(1), text::LABEL).tabular_nums().text_color(ink))))
            .child(named(move || control(2).get(), move || round_button(|| IconGlyph::Close, control(2), ink, Prop::from(false)).on_press(close)));
        let room = signal((0.0_f32, 0.0_f32));
        let picture = dynamic(move || {
            let i = at.get();
            let (come, ratio, failed) = (animated_value(0.0), signal(RATIO), signal(false));
            animate(&come, 1.0, motion::BASE, motion::OUT);
            let wide = move || {
                let (w, h) = room.get();
                px(w.min(h * ratio.get()))
            };
            (total.get() > 0).then(|| {
                view()
                    .w(wide)
                    .aspect_ratio(ratio)
                    .rounded(radius::LG)
                    .overflow_hidden()
                    // A press on the picture itself closes nothing.
                    .focusable(false)
                    .accessible(true)
                    .role(AccessibilityRole::Image)
                    .label(called(i))
                    .bind_opacity(&come)
                    .bind_transform(TransformKind::TranslateX, &come.interpolate(&[0.0, 1.0], &[from.get_untracked() * space::S12.0, 0.0]))
                    .child(
                        nsh_core::element::image(move || nsh_core::element::ImageSrc::from(source(i)))
                            .absolute()
                            .inset(space::S0)
                            .object_fit(ResizeMode::Contain)
                            .fade_duration(duration(motion::FAST))
                            .on_load(move |size: &nsh_core::Size<DevicePixels>| ratio.set(size.width.0 as f32 / (size.height.0 as f32).max(1.0)))
                            .on_error(move |message: &str| {
                                log::error!("image {} failed: {message}", untracked(|| source(i)));
                                failed.set(true);
                            }),
                    )
                    .child(when(failed, move || view().absolute().inset(space::S0).items_center().justify_center().text_color(ink).child(icon().glyph(IconGlyph::Image).size(Size::Large))))
            })
        });
        let arrow = move |forward: bool| {
            let end = move || if forward { at.get() + 1 >= total.get() } else { at.get() == 0 };
            let glyph = if forward { IconGlyph::ChevronRight } else { IconGlyph::ChevronLeft };
            view()
                .absolute()
                .top(space::S0)
                .bottom(space::S0)
                .justify_center()
                .style_when(move || forward, |s| s.right(space::S4))
                .style_when(move || !forward, |s| s.left(space::S4))
                .pointer_events(PointerEvents::BoxNone)
                .child(named(
                    move || control(usize::from(forward)).get(),
                    move || round_button(move || glyph, control(usize::from(forward)), ink, Prop::bind(end)).on_press(move || if forward { on() } else { back() }),
                ))
        };
        let beside = move || size::CONTROL + space::S4 * 2.0;
        let stage = view()
            .relative()
            .flex_1()
            .min_h(space::S0)
            .pointer_events(PointerEvents::BoxNone)
            .child(
                view()
                    .flex_1()
                    .min_h(space::S0)
                    .mx(beside)
                    .items_center()
                    .justify_center()
                    .pointer_events(PointerEvents::BoxNone)
                    .on_layout(move |b: &Bounds<Points>| room.set((b.size.width.0, b.size.height.0)))
                    .child(picture),
            )
            .child(dynamic(move || (total.get() > 1).then(|| arrow(false))))
            .child(dynamic(move || (total.get() > 1).then(|| arrow(true))));
        let thumb = move |i: usize| {
            let here = move || at.get() == i;
            let (lit, this) = (animated_value(opacity::DISABLED), element_ref());
            effect(move || {
                animate(&lit, if here() { 1.0 } else { opacity::DISABLED }, motion::BASE, motion::OUT);
                if here() {
                    this.reveal(RevealOptions::default().animated(!untracked(reduce_motion)));
                }
            });
            state_transition(nsh_base::button())
                .element_ref(&this)
                .accessibility_label(move || Some(called(i)))
                .selected(here)
                .on_press(move || go(Some(i)))
                .size(touch_height(size::CONTROL_LARGE))
                .p(stroke::LINE)
                .rounded(radius::MD)
                .border(stroke::LINE)
                .border_color(move || if here() { ink() } else { AdaptiveColor::TRANSPARENT })
                .focus_visible(move |s| ringed(s).ring_color(ink))
                .bind_opacity(&lit)
                .child(view().rounded(radius::SM).overflow_hidden().child(image().src(Prop::bind(move || source(i))).ratio(1.0).variant(ImageVariant::Bleed)))
        };
        let strip = dynamic(move || {
            let count = total.get();
            (count > 1).then(|| {
                let row = view().flex_row().justify_center().min_w(relative(1.0)).gap(space::S1).px(space::S4).children((0..count).map(thumb));
                scroll().horizontal().scrollbar(false).child(row)
            })
        });
        let words = when(move || says(&caption(at.get())), move || typeset(text(move || caption(at.get())), text::BODY).px(space::S4).text_center().text_color(ink));
        let layer = view()
            .flex_1()
            .bind_opacity(&passage.shown)
            .child(ground)
            .child(bar)
            .child(stage)
            .child(view().gap(space::S3).pt(space::S3).pb_safe_area_plus(space::S4).pointer_events(PointerEvents::BoxNone).child(words).child(strip));
        nsh_base::dialog().label(move || called(at.get())).presentation(ModalPresentation::FullScreen).animation(ModalAnimation::None).on_cancel(close).child(layer)
    };
    // Without a picture there is nothing to show.
    when(move || passage.mounted.get() && total.get() > 0, content)
}
