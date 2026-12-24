//! 0176 SegmentedNav: the views of one list side by side, each with its count, the current one raised or shaded.

use nsh_core::{element::linked_signal, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::state_transition,
    styled::{
        button::height,
        look::{raised, ringed, says, told},
        menu::hugged,
        nav_bar::Glide,
        text::typeset,
    },
    tokens::{color, radius, shadow, space, stroke, text},
};

/// The look of a [`SegmentedNav`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SegmentedNavVariant {
    /// A muted track, the current view raised off it.
    #[default]
    Default,
    /// No track, the current view shaded.
    Ghost,
}

/// The props of [`SegmentedNav`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SegmentedNavProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The names of the views.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The count of each view, after its name; missing ones show nothing.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// The index of the view on show.
    #[prop(default)]
    pub current: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SegmentedNavVariant>,
    /// The height: 32, 36 or 40 pt.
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

/// Links that scroll sideways where they do not fit; the mark of the current one springs to the next and stretches to its length.
#[component]
pub fn SegmentedNav(props: SegmentedNavProps, cx: Scope<SegmentedNavEvent>) -> impl IntoElement {
    let ghost = move || props.variant.get() == SegmentedNavVariant::Ghost;
    let current = linked_signal(move || props.current.get() as usize);
    let views = told(props.items);
    let mark = Glide::new(move || Some(current.get()).filter(|at| views.with(|v| v.contains(at))));
    let inset = move || if ghost() { space::S0 } else { space::S1 };
    let inner = move || touch_height(height(props.size.get()) - inset() * 2.0);
    let item = move |index: ReadSignal<usize>, _: ReadSignal<usize>| {
        let i = index.get_untracked();
        let on = move || current.get() == i;
        let name = move || props.items.with(|t| t.get(i).cloned().unwrap_or_default());
        let count = move || props.counts.with(|t| t.get(i).cloned().unwrap_or_default());
        let link = nsh_base::link()
            .accessibility_label(move || Some(SharedString::from(format!("{} {}", name(), count()).trim_end().to_string())))
            .current(on)
            .on_press(move || {
                current.set(i);
                cx.emit(SegmentedNavEvent::Change(i as u32));
            })
            .on_layout(move |b: &Bounds<Points>| mark.note(i, b.origin.x, b.size.width))
            .flex_row()
            .items_center()
            .justify_center()
            .flex_shrink(0.0)
            .gap(space::S1_5)
            .h(inner)
            .min_w(touch_min())
            .px(move || if props.size.get() == Size::Small { space::S2_5 } else { space::S3 })
            .rounded(radius::MD)
            .border(stroke::BORDER)
            .border_color(AdaptiveColor::TRANSPARENT)
            .text_color(move || if on() { color::foreground() } else { color::muted_foreground() })
            .hover(|s| s.text_color(color::foreground))
            .focus_visible(ringed)
            .child(typeset(text(name).number_of_lines(1), text::LABEL))
            .child(dynamic(move || {
                says(&count()).then(|| typeset(text(count).number_of_lines(1), text::BODY).tabular_nums().text_color(color::muted_foreground))
            }));
        state_transition(link)
    };
    let block = mark.along(
        view()
            .top(space::S0)
            .bottom(space::S0)
            .rounded(radius::MD)
            .bg(move || if ghost() { color::accent() } else { raised() })
            .style_when(move || !ghost(), |s| s.shadow(shadow::SM)),
    );
    let track = view()
        .max_w(relative(1.0))
        .p(inset)
        .rounded(radius::LG)
        .bg(move || if ghost() { AdaptiveColor::TRANSPARENT } else { color::muted() })
        .child(
            scroll().horizontal().child(
                view()
                    .relative()
                    .flex_row()
                    .gap(move || if ghost() { space::S1 } else { space::S0 })
                    .child(block)
                    .child(each(move || views.get(), |i: &usize| *i, item)),
            ),
        );
    hugged(track).role(AccessibilityRole::Navigation).label(props.label).style_when(move || views.with(Vec::is_empty), |s| s.hidden())
}
