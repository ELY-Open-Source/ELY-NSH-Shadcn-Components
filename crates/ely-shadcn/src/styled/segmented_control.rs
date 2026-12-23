//! 0033 SegmentedControl: segments in one frame, an ink block sliding and stretching under the chosen one (reference image 2 segment rows, image 4 mode switch).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{button::height, text::measure, text_field::caption},
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`SegmentedControl`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SegmentedControlVariant {
    /// An ink frame; the chosen segment turns ink.
    #[default]
    Outline,
    /// A muted track; the chosen segment is a framed card on it.
    Solid,
}

/// The props of [`SegmentedControl`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SegmentedControlProps {
    /// The heading above it, shown upper case; screen readers name the group by it.
    pub label: Prop<SharedString>,
    /// The segments' labels, in order.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The chosen segment's index; the control keeps what is chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SegmentedControlVariant>,
    /// The height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing; drawn gray.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`SegmentedControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SegmentedControlEvent {
    /// Another segment was chosen: its index.
    #[args(index)]
    Change(u32),
}

/// Segments the arrow keys move through and choose, narrowing to the width given; the block slides and stretches to the chosen one over `BASE`.
#[component]
pub fn SegmentedControl(props: SegmentedControlProps, cx: Scope<SegmentedControlEvent>) -> impl IntoElement {
    let (variant, size, disabled) = (props.variant, props.size, props.disabled);
    let solid = move || variant.get() == SegmentedControlVariant::Solid;
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let wide = signal(0.0_f32);
    let frames = signal(Vec::<(f32, f32)>::new());
    let (shift, stretch) = (animated_value(0.0), animated_value(0.0));
    effect(move || {
        let (x, w) = frames.with(|f| f.get(chosen.get() as usize).copied().unwrap_or_default());
        animate(&shift, x, motion::BASE, motion::OUT);
        animate(&stretch, if wide.get() > 0.0 { w / wide.get() } else { 0.0 }, motion::BASE, motion::OUT);
    });
    let inner = move || touch_height(height(size.get())) - stroke::BORDER - stroke::BORDER;
    let label = text::LABEL;
    let widest = signal(0.0_f32);
    effect(move || widest.set(props.items.with(|v| v.iter().map(|w| measure(&w.to_uppercase(), label)).fold(0.0, f32::max))));
    let room = signal(0.0_f32);
    let pad = move || {
        if room.get() > 0.0 && room.get() < (widest.get() + space::S3.0 * 2.0) * props.items.with(Vec::len) as f32 {
            space::S1
        } else if size.get() == Size::Small {
            space::S2
        } else {
            space::S3
        }
    };
    let segment = move |name: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let on = move || chosen.get() as usize == index.get();
        let ink = move || {
            if disabled.get() {
                color::disabled()
            } else if on() && !solid() {
                color::primary_foreground()
            } else if on() {
                color::foreground()
            } else {
                color::muted_foreground()
            }
        };
        state_transition(
            nsh_base::radio()
                .checked(move || on())
                .disabled(disabled)
                .accessibility_label(move || Some(name.get()))
                .on_change(move |_: &bool| {
                    let at = index.get_untracked() as u32;
                    chosen.set(at);
                    cx.emit(SegmentedControlEvent::Change(at));
                })
                .flex_grow(1.0)
                .flex_shrink(1.0)
                .min_w(move || px(name.with(|n| measure(&n.to_uppercase(), label)) + pad().0 * 2.0 + stroke::BORDER.0))
                .h(inner)
                .on_layout(move |frame: &Bounds<Points>| {
                    let at = index.get_untracked();
                    frames.update(|f| {
                        if f.len() <= at {
                            f.resize(at + 1, (0.0, 0.0));
                        }
                        f[at] = (frame.origin.x.0, frame.size.width.0);
                    });
                })
                .items_center()
                .justify_center()
                .px(pad)
                .border_l(move || if index.get() > 0 && !solid() { stroke::HAIRLINE } else { space::S0 })
                .border_color(color::border)
                .text_color(ink)
                .hover(move |s| s.text_color(move || if on() && !solid() { color::primary_foreground() } else { color::foreground() }))
                .focus_visible(|s| s.text_color(color::ring))
                .child(
                    text(name)
                        .number_of_lines(1)
                        .font_family(label.font)
                        .font_weight(FontWeight(label.weight))
                        .text_size(label.size)
                        .uppercase(),
                ),
        )
    };
    let block = view()
        .absolute()
        .top(space::S0)
        .left(space::S0)
        .h(inner)
        .w(move || px(wide.get()))
        .origin_left()
        .bg(move || {
            if disabled.get() {
                color::muted()
            } else if solid() {
                color::card()
            } else {
                color::primary()
            }
        })
        .border(move || if solid() { stroke::BORDER } else { space::S0 })
        .border_color(color::foreground)
        .rounded(move || if solid() { radius::KEY } else { radius::NONE })
        .bind_transform(TransformKind::TranslateX, &shift)
        .bind_transform(TransformKind::ScaleX, &stretch);
    view().gap(space::S2).flex_shrink(1.0).min_h(auto()).child(caption(text(props.label).number_of_lines(1))).child(
        view()
            .rounded(radius::MICRO)
            .border(stroke::BORDER)
            .border_color(move || {
                if disabled.get() {
                    color::disabled()
                } else if solid() {
                    color::muted()
                } else {
                    color::foreground()
                }
            })
            .bg(move || if solid() { color::muted() } else { color::card() })
            .overflow_hidden()
            .on_layout(move |frame: &Bounds<Points>| room.set(frame.size.width.0 - stroke::BORDER.0 * 2.0))
            .child(
                scroll().horizontal().child(
                    nsh_base::radio_group()
                        .accessibility_label(move || Some(props.label.get()))
                        .relative()
                        .flex_row()
                        .min_w(relative(1.0))
                        .on_layout(move |frame: &Bounds<Points>| wide.set(frame.size.width.0))
                        .child(block)
                        .child(each(props.items, SharedString::clone, segment)),
                ),
            ),
    )
}
