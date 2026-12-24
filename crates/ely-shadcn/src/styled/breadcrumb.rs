//! 0111 Breadcrumb: the path to the page as links; where there is little room its middle levels fold into a button.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_min,
    motion::state_transition,
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        icon_button::{IconButtonVariant, icon_button},
        look::ringed,
        text::typeset,
    },
    tokens::{color, radius, size, space, text},
};

/// The look of a [`Breadcrumb`]; `chevron` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BreadcrumbVariant {
    /// Chevrons between the levels.
    #[default]
    Chevron,
    /// Slashes between the levels, as in an address.
    Slash,
}

/// The props of [`Breadcrumb`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbProps {
    /// The levels, root first; the last is the page the user is on.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// What screen readers call the path.
    pub label: Prop<SharedString>,
    /// What screen readers say for the button that shows the folded levels.
    pub expand: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BreadcrumbVariant>,
}

/// What a [`Breadcrumb`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BreadcrumbEvent {
    /// A level above the page was pressed: its index.
    #[args(index)]
    Navigate(u32),
}

/// Width under which a path of more than three levels folds its middle.
const FOLD: f32 = space::S16.0 * 6.0;

/// Links up the path and the current page; a press, Return or Space reports the level, and the fold button shows the levels it hides.
#[component]
pub fn Breadcrumb(props: BreadcrumbProps, cx: Scope<BreadcrumbEvent>) -> impl IntoElement {
    let wide = signal(f32::MAX);
    let open = signal(false);
    let count = move || props.items.with(Vec::len);
    let gap = if is_desktop() { space::S2_5 } else { space::S1_5 };
    let folded = move || !open.get() && count() > 3 && wide.get() < FOLD;
    let divider = move || {
        dynamic(move || match props.variant.get() {
            BreadcrumbVariant::Chevron => icon().glyph(IconGlyph::ChevronRight).variant(IconVariant::Muted).size(Size::Small).into_element(),
            BreadcrumbVariant::Slash => typeset(text("/"), text::BODY).accessibility_elements_hidden(true).text_color(color::muted_foreground).into_element(),
        })
    };
    let level = move |name: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        dynamic(move || {
            let (at, last) = (index.get(), index.get() + 1 == count());
            let hidden = folded() && at > 0 && at + 2 < count();
            if hidden && at > 1 {
                return None;
            }
            let target = if hidden {
                icon_button().glyph(IconGlyph::More).label(props.expand).variant(IconButtonVariant::Ghost).size(Size::Small).on_press(move || open.set(true)).into_element()
            } else {
                let link = nsh_base::link()
                    .current(last)
                    .accessibility_label(move || Some(name.get()))
                    .on_press(move || {
                        if !last {
                            cx.emit(BreadcrumbEvent::Navigate(at as u32));
                        }
                    })
                    .min_w(touch_min())
                    .min_h(touch_min())
                    .items_center()
                    .justify_center()
                    .rounded(radius::SM)
                    .text_color(move || if last { color::foreground() } else { color::muted_foreground() })
                    .hover(|s| s.text_color(color::foreground))
                    .focus_visible(ringed)
                    .child(typeset(text(name).number_of_lines(1), text::BODY));
                state_transition(link).into_element()
            };
            Some(
                view()
                    .flex_row()
                    .items_center()
                    .gap(gap)
                    .child((at > 0).then(divider))
                    .child(target),
            )
        })
    };
    view()
        .role(AccessibilityRole::Navigation)
        .label(props.label)
        .w_full()
        .min_h(size::CONTROL_SMALL)
        .justify_center()
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(view().flex_row().flex_wrap().items_center().gap(gap).child(each(props.items, SharedString::clone, level)))
}
