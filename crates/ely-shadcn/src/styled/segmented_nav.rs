//! 0176 SegmentedNav: a few filtered views of one list as numbered segments, each with its count (reference image 2 segment rows, image 8 counter windows).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{button::height, text::typeset},
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`SegmentedNav`]; `strip` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SegmentedNavVariant {
    /// Segments on a card strip, a vermilion bar over the current one.
    #[default]
    Strip,
    /// Open segments, the current one's count on an ink plate.
    Open,
}

/// The props of [`SegmentedNav`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SegmentedNavProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The views.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The count of each view, in the counter window.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// The view on show.
    #[prop(default)]
    pub current: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SegmentedNavVariant>,
    /// The height: 32, 40 or 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`SegmentedNav`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SegmentedNavEvent {
    /// A view was chosen: its index.
    #[args(index)]
    Change(u32),
}

/// Segment links, scrolling sideways when they outrun the width: the vermilion bar slides to the chosen view, its counter flips up.
#[component]
pub fn SegmentedNav(props: SegmentedNavProps, cx: Scope<SegmentedNavEvent>) -> impl IntoElement {
    let open = move || props.variant.get() == SegmentedNavVariant::Open;
    let current = signal(props.current.get_untracked() as usize);
    effect(move || current.set(props.current.get() as usize));
    let spans = signal(Vec::<(f32, f32)>::new());
    let (shift, stretch) = (animated_value(0.0), animated_value(0.0));
    effect(move || {
        let (x, w) = spans.with(|s| s.get(current.get()).copied().unwrap_or_default());
        animate(&shift, x, motion::BASE, motion::OUT);
        animate(&stretch, w / stroke::BORDER.0, motion::BASE, motion::OUT);
    });
    let segment = move |i: usize| {
        let here = move || current.get() == i;
        let flip = animated_value(0.0);
        effect(move || {
            if here() && !reduce_motion() {
                flip.keyframes([Keyframe::new(space::S2.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
            }
        });
        let name = move || props.items.with(|t| t.get(i).cloned().unwrap_or_default());
        let count = move || props.counts.with(|t| t.get(i).cloned().unwrap_or_default());
        state_transition(nsh_base::link())
            .accessibility_label(move || Some(SharedString::from(format!("{} {}", name(), count()).trim_end().to_string())))
            .current(move || here())
            .on_press(move || {
                current.set(i);
                cx.emit(SegmentedNavEvent::Change(i as u32));
            })
            .on_layout(move |b: &Bounds<Points>| {
                spans.update(|s| {
                    if s.len() <= i {
                        s.resize(i + 1, (0.0, 0.0));
                    }
                    s[i] = (b.origin.x.0, b.size.width.0);
                })
            })
            .flex_row()
            .items_center()
            .gap(space::S2)
            .h(move || touch_height(height(props.size.get())))
            .px(space::S3)
            .border_r(move || if open() { space::S0 } else { stroke::HAIRLINE })
            .border_color(color::border)
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.bg(color::muted))
            .child(typeset(text(name), text::LABEL).uppercase().text_color(move || if here() { color::foreground() } else { color::muted_foreground() }))
            .child(
                view()
                    .px(space::S1)
                    .rounded(radius::KEY)
                    .overflow_hidden()
                    .style_when(move || count().is_empty(), |s| s.hidden())
                    .bg(move || if here() && open() { color::foreground() } else { color::muted() })
                    .child(typeset(text(count), text::MICRO).bind_transform(TransformKind::TranslateY, &flip).text_color(move || if here() && open() { color::background() } else { color::foreground() })),
            )
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Navigation)
        .label(props.label)
        .self_start()
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .min_h(auto())
        .rounded(radius::MICRO)
        .border(move || if open() { space::S0 } else { stroke::BORDER })
        .border_color(color::foreground)
        .bg(move || if open() { AdaptiveColor::TRANSPARENT } else { color::card() })
        .overflow_hidden()
        .child(
            scroll().horizontal().child(
                view()
                    .child(view().absolute().top(space::S0).left(space::S0).w(stroke::BORDER).h(stroke::FOCUS).bg(color::accent).origin_left().bind_transform(TransformKind::TranslateX, &shift).bind_transform(TransformKind::ScaleX, &stretch))
                    .child(dynamic(move || view().flex_row().children((0..props.items.with(Vec::len)).map(segment)))),
            ),
        )
}
