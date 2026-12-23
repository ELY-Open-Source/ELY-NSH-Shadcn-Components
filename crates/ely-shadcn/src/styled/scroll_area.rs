//! 0106 ScrollArea: a scrolling region with a thin rounded thumb that shows under a pointer or while it scrolls.

use nsh_base::{ScrollbarMode, ScrollbarMotion};
use nsh_core::{PointerEvents, ScrollbarSetting, prelude::*};

use crate::{
    Size,
    motion::control_transition,
    tokens::{color, motion, opacity, radius, space, stroke},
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

/// A region of a fixed height that takes the keyboard focus, so that keys scroll it too.
#[component]
pub fn ScrollArea(props: ScrollAreaProps) -> impl IntoElement {
    let thumb = move || props.variant.get() == ScrollAreaVariant::Default;
    let content = element_ref();
    let bar = move || {
        let rail = nsh_base::scrollbar()
            .scroll(content)
            .mode(if is_desktop() { ScrollbarMode::Always } else { ScrollbarMode::Scrolling })
            .motion(fades())
            .min_thumb_length(space::S8)
            .thumb_style(|s| s.rounded(radius::FULL).bg(|| color::muted_foreground().opacity(opacity::RING)))
            .size_full()
            .p(stroke::BORDER);
        control_transition(view())
            .absolute()
            .top(space::S0)
            .right(space::S0)
            .bottom(space::S0)
            .w(space::S2)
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
                .scrollbar(move || ScrollbarSetting::from(!thumb()))
                .child(view().child(props.children)),
        )
        .child(when(thumb, bar))
}
