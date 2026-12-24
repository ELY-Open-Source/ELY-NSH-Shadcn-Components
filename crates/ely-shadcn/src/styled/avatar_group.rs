//! 0089 AvatarGroup: overlapping avatars ringed in the page color, the ones past the most counted in a last circle.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_min, touch_slop},
    motion::{spring, state_transition},
    styled::{
        avatar::{avatar, metrics},
        icon::{IconGlyph, icon},
        look::{ringed, says},
        text::{measure, typeset},
    },
    tokens::{color, motion, radius, space, stroke},
};

/// The look of an [`AvatarGroup`]; `stack` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AvatarGroupVariant {
    /// Avatars that overlap, and spread apart under a pointer or after a press.
    #[default]
    Stack,
    /// Avatars side by side.
    Row,
}

/// The props of [`AvatarGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarGroupProps {
    /// The people's names.
    pub names: Prop<Vec<SharedString>>,
    /// What screen readers call the group, before the names.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The most avatars before the count; fewer show where they do not fit.
    #[prop(default = 4)]
    pub max: Prop<u32>,
    /// The count's text: `{n}` is how many more; empty shows a figure.
    #[prop(default)]
    pub overflow: Prop<SharedString>,
    /// What screen readers hear for the count: `{n}` is how many more; without it they hear every name.
    #[prop(default)]
    pub more: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AvatarGroupVariant>,
    /// The avatar side: 24, 32 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What an [`AvatarGroup`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AvatarGroupEvent {
    /// The group was pressed.
    Press,
}

/// The part of an avatar that lies under the next, small enough to keep its initials clear.
pub(crate) const OVERLAP: f32 = 0.125;

/// The room between avatars that do not overlap.
const GAP: Points = space::S1;

/// The room beside a count that is wider than its circle.
const PAD: Points = space::S0_5;

/// A group, one button to screen readers; its avatars spring apart over what stands beside it, to the side that has the room.
#[component]
pub fn AvatarGroup(props: AvatarGroupProps, cx: Scope<AvatarGroupEvent>) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let stacked = move || variant.get() == AvatarGroupVariant::Stack;
    let side = move || metrics(size.get()).0;
    let overlap = move || side() * OVERLAP;
    let step = move || if stacked() { side() - overlap() } else { side() + GAP };
    let count = move || props.names.with(Vec::len);
    let most = move || count().min(props.max.get() as usize);
    let counted = move |n: usize| SharedString::from(props.overflow.with(|t| t.replace("{n}", &n.to_string())));
    // The circle of a count widens for its words, to twice its height at most.
    let tail = move |n: usize| {
        let words = props.overflow.with(|o| says(o)).then(|| px(measure(&counted(n), metrics(size.get()).1).ceil()) + PAD * 2.0);
        words.unwrap_or_default().max(side()).min(side() * 2.0)
    };
    let taken = move |faces: usize| match count() - faces {
        0 if faces == 0 => space::S0,
        0 => step() * (faces - 1) as f32 + side(),
        left => step() * faces as f32 + tail(left),
    };
    let wanted = move || taken(most());
    let room = signal(None::<Points>);
    let shown = computed(move || match room.get() {
        // Layout rounds to pixels, so a point less is still the width asked for.
        Some(room) => (0..=most()).rev().find(|faces| taken(*faces) <= room + stroke::BORDER).unwrap_or(0),
        _ => most(),
    });
    let rest = move || count() - shown.get();
    let (hovered, pinned, edges) = (signal(false), signal(false), signal((0.0_f32, 0.0_f32)));
    let gaps = move || (shown.get() + usize::from(rest() > 0)).saturating_sub(1).max(1) as f32;
    let apart = move || (overlap() + GAP).0;
    let free = move || (edges.get().0, window().width.0 - edges.get().1);
    let leftward = computed(move || free().1 < apart() * gaps() && free().0 > free().1);
    let spread = move || apart().min((if leftward.get() { free().0 } else { free().1 }).max(0.0) / gaps());
    let fan = animated_value(0.0);
    effect(move || spring(&fan, if stacked() && (hovered.get() || pinned.get()) { spread() } else { 0.0 }, motion::SNAP));
    let numbered = move |template: Prop<SharedString>| template.with(|t| t.replace("{n}", &rest().to_string()));
    let announce = move || {
        let counted = rest() > 0 && props.more.with(|m| says(m));
        let told = if counted { shown.get() } else { count() };
        let mut people = props.names.with(|n| n[..told].iter().filter(|name| says(name)).map(ToString::to_string).collect::<Vec<_>>());
        people.extend(counted.then(|| numbered(props.more)));
        let said = [props.label.get().to_string(), people.join(", ")].into_iter().filter(|part| says(part)).collect::<Vec<_>>();
        SharedString::from(if said.is_empty() { count().to_string() } else { said.join(": ") })
    };
    let circles = dynamic(move || {
        let (faces, n) = (shown.get(), shown.get() + usize::from(rest() > 0));
        let circle = move |i: usize| {
            let from_home = if leftward.get() { i as f32 - (n - 1) as f32 } else { i as f32 };
            let face = if i < faces {
                avatar().name(move || props.names.with(|names| names.get(i).cloned().unwrap_or_default())).size(size).into_element()
            } else {
                view()
                    .h(side)
                    .min_w(side)
                    .max_w(move || side() * 2.0)
                    .px(PAD)
                    .items_center()
                    .justify_center()
                    .rounded(radius::FULL)
                    .bg(color::muted)
                    .text_color(color::muted_foreground)
                    .child(
                        when(move || props.overflow.with(|o| says(o)), move || {
                            typeset(text(move || counted(rest())).number_of_lines(1), metrics(size.get()).1)
                        })
                        .otherwise(|| icon().glyph(IconGlyph::Users).size(Size::Small)),
                    )
                    .into_element()
            };
            view()
                .ml(match i {
                    0 => space::S0,
                    _ if stacked() => -overlap(),
                    _ => GAP,
                })
                .rounded(radius::FULL)
                .style_when(stacked, |s| s.ring(stroke::LINE).ring_color(color::background))
                .bind_transform(TransformKind::TranslateX, &fan.mul(from_home))
                .child(face)
        };
        view().flex_row().children((0..n).map(circle).collect::<Vec<_>>())
    });
    let place = element_ref();
    let look_around = move || {
        spawn(async move {
            if let Some(at) = place.measure().await {
                edges.set((at.page.x.0, (at.page.x + at.frame.size.width).0));
            }
        });
    };
    let group = nsh_base::button()
        .accessibility_label(move || Some(announce()))
        .on_press(move || {
            look_around();
            pinned.update(|p| *p = !*p);
            cx.emit(AvatarGroupEvent::Press);
        })
        .on_mouse_enter(move |_: &MouseEvent| {
            look_around();
            hovered.set(is_desktop());
        })
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_layout(move |frame: &Bounds<Points>| {
            room.set(Some(frame.size.width));
            look_around();
        })
        .hit_slop(move || touch_slop(nsh_core::Size::new(side(), side())))
        .self_start()
        .w(wanted)
        .min_w(touch_min())
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .z_index(move || i32::from(hovered.get() || pinned.get()))
        .rounded(radius::FULL)
        .focus_visible(ringed)
        .child(view().element_ref(&place).child(circles));
    state_transition(group)
}
