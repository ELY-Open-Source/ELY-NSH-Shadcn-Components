//! 0106 ScrollArea: a scrolling region with a thin rounded thumb that shows under a pointer or while it scrolls.

use nsh_base::{ScrollbarMode, ScrollbarMotion};
use nsh_core::{PointerEvents, ScrollbarSetting, element::StyleRefinement, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::control_transition,
    tokens::{color, motion, opacity, radius, size, space, stroke},
};

/// The look of a [`ScrollArea`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ScrollAreaVariant {
    /// A thin rounded thumb over the right edge, there while a pointer or the keyboard focus is in the region; dragging it scrolls.
    #[default]
    Default,
    /// The platform's own scroll indicator.
    Native,
}

/// The props of [`ScrollArea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrollAreaProps {
    /// What screen readers call the region.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ScrollAreaVariant>,
    /// The height: 192, 320 or 512 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// What scrolls.
    pub children: Prop<Children>,
}

/// The height at `size`.
fn height(size: Size) -> Points {
    match size {
        Size::Small => space::S16 * 3.0,
        Size::Default => space::S16 * 5.0,
        Size::Large => space::S16 * 8.0,
    }
}

/// How the thumb comes and goes on touch screens: it stays for `TICK` after the last scroll.
fn fades() -> ScrollbarMotion {
    let mut fades = ScrollbarMotion::default();
    (fades.idle, fades.enter, fades.exit) = (motion::TICK.into(), motion::FAST.into(), motion::BASE.into());
    fades
}

/// The thumb: a bar as wide as its track, or on touch screens one along the right of a target a finger can hold.
fn thumb(style: StyleRefinement) -> StyleRefinement {
    let fill = || color::muted_foreground().opacity(opacity::RING);
    if is_desktop() { style.rounded(radius::FULL).bg(fill) } else { style.rounded_r(radius::SM).border_r(space::S1_5).border_color(fill) }
}

/// A region of a fixed height that takes the keyboard focus, so that keys scroll it too.
#[component]
pub fn ScrollArea(props: ScrollAreaProps) -> impl IntoElement {
    let own = move || props.variant.get() == ScrollAreaVariant::Default;
    let content = element_ref();
    let bar = move || {
        let rail = nsh_base::scrollbar()
            .scroll(content)
            .mode(if is_desktop() { ScrollbarMode::Always } else { ScrollbarMode::Scrolling })
            .motion(fades())
            .min_thumb_length(touch_height(space::S8))
            .thumb_style(thumb)
            .size_full()
            .p(stroke::BORDER);
        control_transition(view())
            .absolute()
            .top(space::S0)
            .right(space::S0)
            .bottom(space::S0)
            .w(if is_desktop() { space::S2 } else { size::TOUCH_MIN + stroke::BORDER * 2.0 })
            .pointer_events(PointerEvents::BoxNone)
            .when(is_desktop(), |v| v.opacity(0.0).group_hover(|s| s.opacity(1.0)).group_focus_within(|s| s.opacity(1.0)))
            .child(rail)
    };
    view()
        .group()
        .relative()
        .h(move || height(props.size.get()))
        .overflow_hidden()
        .child(
            scroll()
                .element_ref(&content)
                .role(AccessibilityRole::Region)
                .label(props.label)
                .focusable(true)
                .focus_visible(|s| s.inset_ring(stroke::LINE).inset_ring_color(color::ring))
                .size_full()
                .scrollbar(move || ScrollbarSetting::from(!own()))
                .child(view().child(props.children)),
        )
        .child(when(own, bar))
}
