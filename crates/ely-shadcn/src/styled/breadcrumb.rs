//! 0111 Breadcrumb: the path to the page, upper-case crumbs between slashes or arrows, each fading in along the path; narrow screens fold the middle levels behind a key (reference image 6 source paths, image 2 module headers).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_min,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        text::typeset,
    },
    tokens::{color, motion, space, stroke, text},
};

/// The look of a [`Breadcrumb`]; `slash` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BreadcrumbVariant {
    /// Crumbs between slashes, as a file path.
    #[default]
    Slash,
    /// Crumbs between arrows, as a signal path.
    Arrow,
}

/// The props of [`Breadcrumb`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbProps {
    /// The levels, root first; the last is the page the user is on.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// What screen readers call the trail.
    pub label: Prop<SharedString>,
    /// What screen readers say for the key that shows the folded levels.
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

/// Width under which a trail of more than three levels folds its middle.
const FOLD: f32 = space::S9.0 * 6.0;

/// Crumbs that are links, the last one the current page; a press, Return or Space reports the level, and the fold key shows the levels it hides.
#[component]
pub fn Breadcrumb(props: BreadcrumbProps, cx: Scope<BreadcrumbEvent>) -> impl IntoElement {
    let variant = props.variant;
    let wide = signal(f32::MAX);
    let open = signal(false);
    let count = move || props.items.with(Vec::len);
    let folded = move || !open.get() && count() > 3 && wide.get() < FOLD;
    let crumb = move |name: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        dynamic(move || {
            let (at, last) = (index.get(), index.get() + 1 == count());
            let hidden = folded() && at > 0 && at + 2 < count();
            if hidden && at > 1 {
                return None;
            }
            let shown = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
            animate(&shown, 1.0, motion::BASE + motion::FAST * at as f32, motion::OUT);
            Some(
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .bind_opacity(&shown)
                    .bind_transform(TransformKind::TranslateX, &shown.interpolate(&[0.0, 1.0], &[-space::S2.0, 0.0]))
                    .child(dynamic(move || {
                        (at > 0).then(|| match variant.get() {
                            BreadcrumbVariant::Arrow => icon().glyph(IconGlyph::ArrowRight).size(Size::Small).text_color(color::muted_foreground).into_element(),
                            BreadcrumbVariant::Slash => typeset(text("/"), text::LABEL).text_color(color::border).into_element(),
                        })
                    }))
                    .child(dynamic(move || {
                        if hidden {
                            state_transition(nsh_base::button())
                                .accessibility_label(move || Some(props.expand.get()))
                                .on_press(move || open.set(true))
                                .min_w(touch_min())
                                .min_h(touch_min())
                                .items_center()
                                .justify_center()
                                .px(space::S1)
                                .border(stroke::HAIRLINE)
                                .border_color(color::border)
                                .text_color(color::muted_foreground)
                                .hover(|s| s.text_color(color::foreground).border_color(color::foreground))
                                .focus_visible(|s| s.border_color(color::ring))
                                .child(typeset(text("…"), text::LABEL))
                                .into_element()
                        } else {
                            state_transition(nsh_base::link())
                                .group()
                                .current(last)
                                .accessibility_label(move || Some(name.get()))
                                .on_press(move || {
                                    if !last {
                                        cx.emit(BreadcrumbEvent::Navigate(at as u32));
                                    }
                                })
                                .min_w(touch_min())
                                .min_h(touch_min())
                                .justify_center()
                                .flex_row()
                                .items_center()
                                .gap(space::S1)
                                .text_color(move || if last { color::foreground() } else { color::muted_foreground() })
                                .hover(|s| s.text_color(color::foreground))
                                .focus_visible(|s| s.text_color(color::ring))
                                .child(last.then(|| view().size(space::S1).bg(color::accent)))
                                .child(typeset(text(name).number_of_lines(1), text::LABEL).border_b(stroke::HAIRLINE).border_color(AdaptiveColor::TRANSPARENT).group_hover(|s| s.border_color(color::accent)))
                                .into_element()
                        }
                    })),
            )
        })
    };
    view()
        .role(AccessibilityRole::Navigation)
        .label(props.label)
        .w_full()
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(view().flex_row().flex_wrap().items_center().gap(space::S2).child(each(props.items, SharedString::clone, crumb)))
}
