//! 0033 SegmentedControl: segments on one track, a raised thumb springing under the chosen one.

use std::collections::HashMap;

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::{spring, state_transition},
    styled::{
        button::height,
        look::{choices, dimmed, raised, ringed, says},
        tab::edge,
        text::{measure, typeset},
        text_field::caption,
    },
    tokens::{color, motion, radius, shadow, space, stroke, text},
};

/// The look of a [`SegmentedControl`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SegmentedControlVariant {
    /// A muted track; the chosen segment is raised off it.
    #[default]
    Default,
    /// Joined segments in one border; the chosen one is filled.
    Outline,
}

/// The props of [`SegmentedControl`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SegmentedControlProps {
    /// The heading above it; screen readers name the group by it.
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
    /// The height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing.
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

/// How far the thumb of a track stands from the track's edges.
const INSET: Points = space::S0_5;

/// Segments the arrow keys move through and choose, narrowing to the width given; the thumb springs and stretches to the chosen one.
#[component]
pub fn SegmentedControl(props: SegmentedControlProps, cx: Scope<SegmentedControlEvent>) -> impl IntoElement {
    let (variant, size, disabled) = (props.variant, props.size, props.disabled);
    let outline = move || variant.get() == SegmentedControlVariant::Outline;
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    // By name: a segment that only changes its place among the items is not laid out again.
    let frames = signal(HashMap::<SharedString, (f32, f32)>::new());
    effect(move || props.items.with(|items| frames.update(|f| f.retain(|name, _| items.contains(name)))));
    let thumb = signal((0.0_f32, 0.0_f32));
    let (shift, stretch) = (animated_value(0.0), animated_value(1.0));
    effect(move || {
        let name = props.items.with(|v| v.get(chosen.get() as usize).filter(|name| says(name)).cloned());
        let (x, w) = name.and_then(|name| frames.with(|f| f.get(&name).copied())).unwrap_or_default();
        let (_, before) = thumb.get_untracked();
        if (x, w) == thumb.get_untracked() {
            return;
        }
        thumb.set((x, w));
        if w <= 0.0 {
            return;
        }
        if before > 0.0 {
            stretch.set(before / w);
            spring(&shift, x, motion::SNAP);
        } else {
            shift.set(x);
        }
        spring(&stretch, 1.0, motion::SNAP);
    });
    let inset = move || if outline() { space::S0 } else { INSET };
    let inner = move || touch_height(height(size.get()) - inset() * 2.0 - stroke::BORDER * 2.0);
    let label = text::LABEL;
    let width = move |name: &str, pad: Points| (measure(name, label) + (pad + stroke::BORDER).0 * 2.0).max(touch_min().0);
    let wide = move || if size.get() == Size::Small { space::S2_5 } else { space::S3 };
    let natural = computed(move || props.items.with(|v| v.iter().filter(|name| says(name)).map(|name| width(name, wide())).sum::<f32>()));
    let room = signal(0.0_f32);
    let pad = move || {
        if room.get() > 0.0 && room.get() < natural.get() - stroke::BORDER.0 { space::S1 } else { wide() }
    };
    let segment = move |choice: ReadSignal<(usize, SharedString)>, _: ReadSignal<usize>| {
        let (index, name) = (computed(move || choice.with(|c| c.0)), computed(move || choice.with(|c| c.1.clone())));
        let on = move || chosen.get() as usize == index.get();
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
                .min_w(move || px(name.with(|n| width(n, pad()))))
                .h(inner)
                .on_layout(move |frame: &Bounds<Points>| {
                    let at = (frame.origin.x.0, frame.size.width.0);
                    frames.update(|f| {
                        f.insert(name.get_untracked(), at);
                    });
                })
                .items_center()
                .justify_center()
                .px(pad)
                .rounded(radius::MD)
                .border(stroke::BORDER)
                .border_color(AdaptiveColor::TRANSPARENT)
                .text_color(move || if on() { color::foreground() } else { color::muted_foreground() })
                .hover(|s| s.text_color(color::foreground))
                .focus_visible(ringed)
                .child(typeset(text(name).number_of_lines(1), label)),
        )
    };
    let block = view()
        .absolute()
        .top(space::S0)
        .left(space::S0)
        .h(inner)
        .w(move || px(thumb.get().1))
        .origin_left()
        .rounded(radius::MD)
        .bg(move || if outline() { color::accent() } else { raised() })
        .style_when(move || !outline(), |s| s.border(stroke::BORDER).border_color(edge).shadow(shadow::SM))
        .style_when(move || thumb.get().1 <= 0.0, |s| s.hidden())
        .bind_transform(TransformKind::TranslateX, &shift)
        .bind_transform(TransformKind::ScaleX, &stretch);
    view().gap(space::S2).flex_shrink(1.0).min_h(auto()).child(caption(text(props.label).number_of_lines(1))).child(
        view()
            .self_start()
            .max_w(relative(1.0))
            .p(inset)
            .rounded(radius::LG)
            .border(stroke::BORDER)
            .border_color(move || if outline() { color::input() } else { AdaptiveColor::TRANSPARENT })
            .bg(move || if outline() { raised() } else { color::muted() })
            .style_when(move || disabled.get(), dimmed)
            .on_layout(move |frame: &Bounds<Points>| room.set(frame.size.width.0 - (inset() + stroke::BORDER).0 * 2.0))
            // Holds the track at the width it wants, so that closer segments do not narrow it and stay close for good.
            .child(view().h(space::S0).w(move || px(natural.get())).max_w(relative(1.0)))
            .child(
                scroll().horizontal().child(
                    nsh_base::radio_group()
                        .accessibility_label(move || Some(props.label.get()))
                        .relative()
                        .flex_row()
                        .min_w(relative(1.0))
                        .child(block)
                        .child(each(choices(props.items), |c: &(usize, SharedString)| c.1.clone(), segment)),
                ),
            ),
    )
}
