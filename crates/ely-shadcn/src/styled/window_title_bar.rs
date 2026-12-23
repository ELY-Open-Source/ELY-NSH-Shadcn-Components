//! 0283 WindowTitleBar: the window's own title row, the app's name, the open document and its unsaved mark, kept clear of the system's window keys (reference image 3 panel header, image 2 module labels).

use nsh_core::{TransformKind, element::desktop::current_window, prelude::*};

use crate::{
    adaptive::touch_height,
    IconGlyph, Size, icon,
    styled::text::{measure, typeset},
    tokens::{TypeStyle, color, motion, size, space, stroke, text},
};

/// The look of a [`WindowTitleBar`]; `leading` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum WindowTitleBarVariant {
    /// Name and document at the left, the app's keys at the right.
    #[default]
    Leading,
    /// Name and document centered over the bar, the app's keys at the right.
    Centered,
}

/// The props of [`WindowTitleBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WindowTitleBarProps {
    /// The app's name, shown upper case.
    pub title: Prop<SharedString>,
    /// The open document's path; empty shows none.
    #[prop(default)]
    pub document: Prop<SharedString>,
    /// The unsaved mark's word; empty while the document is saved.
    #[prop(default)]
    pub edited: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<WindowTitleBarVariant>,
    /// The app's keys at the right.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// A title bar: pressing and dragging it moves the window, the words fade to gray while the window is in the background, and the unsaved mark slides in beside the document.
#[component]
pub fn WindowTitleBar(props: WindowTitleBarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let window = current_window();
    let focused = signal(true);
    effect(move || focused.set(window.state().is_none_or(|s| s.focused)));
    let centered = move || props.variant.get() == WindowTitleBarVariant::Centered;
    let ink = move || if focused.get() { color::foreground() } else { color::muted_foreground() };
    let (bar, side) = (signal(0.0_f32), signal(0.0_f32));
    let room = move || bar.get() - space::S3.0 * 2.0 - if centered() { side.get() * 2.0 } else { side.get() + space::S3.0 };
    let tagged = move |words: &str, style: TypeStyle| space::S2.0 + space::S4.0 + space::S1.0 + measure(words, style);
    let roomy = move || {
        let marked = if props.edited.with(|e| e.is_empty()) { 0.0 } else { tagged(&props.edited.get().to_uppercase(), text::MICRO) };
        bar.get() == 0.0 || space::S3.0 + space::S2.0 + measure(&props.title.get(), text::LABEL) + tagged(&props.document.get(), text::INPUT) + marked <= room()
    };
    let mark = move || {
        let (fade, shift) = (animated_value(1.0), animated_value(0.0));
        if !reduce_motion() {
            fade.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
            shift.keyframes([Keyframe::new(-space::S3.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
        }
        view()
            .flex_row()
            .items_center()
            .gap(space::S1)
            .flex_shrink_0()
            .bind_opacity(&fade)
            .bind_transform(TransformKind::TranslateX, &shift)
            .child(icon().glyph(IconGlyph::Pen).size(Size::Small).text_color(color::accent))
            .child(typeset(text(props.edited), text::MICRO).uppercase().text_color(color::accent))
    };
    let words = move || {
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .min_w(space::S0)
            .flex_shrink(1.0)
            .child(view().size(space::S3).border(stroke::BORDER).border_color(ink).bg(move || if focused.get() { color::foreground() } else { color::card() }))
            .child(typeset(text(props.title), text::LABEL).uppercase().number_of_lines(1).flex_shrink(1.0).text_color(ink).role(AccessibilityRole::Header))
            .child(when(
                move || !props.document.get().is_empty() && roomy(),
                move || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap(space::S1)
                        .min_w(space::S0)
                        .flex_shrink(1.0)
                        .text_color(color::muted_foreground)
                        .child(icon().glyph(IconGlyph::File).size(Size::Small))
                        .child(typeset(text(props.document), text::INPUT).number_of_lines(1).flex_shrink(1.0).text_color(color::muted_foreground))
                },
            ))
            .child(when(move || !props.edited.get().is_empty(), mark))
    };
    let keys = move || view().flex_row().justify_end().child(view().flex_row().items_center().gap(space::S1).on_layout(move |frame: &Bounds<Points>| side.set(frame.size.width.0)).child(props.children));
    nsh_base::title_bar()
        .accessibility_label(props.title)
        .min_h(touch_height(size::CONTROL_LARGE))
        .on_layout(move |frame: &Bounds<Points>| bar.set(frame.size.width.0))
        .px(space::S3)
        .gap(space::S3)
        .items_center()
        .bg(color::card)
        .border_b(stroke::BORDER)
        .border_color(color::foreground)
        .child(dynamic(move || {
            if centered() {
                view()
                    .flex_row()
                    .flex_1()
                    .items_center()
                    .child(view().flex_1())
                    .child(words())
                    .child(keys().flex_1())
                    .into_element()
            } else {
                view().flex_row().flex_1().items_center().justify_between().gap(space::S3).child(words()).child(keys()).into_element()
            }
        }))
}
