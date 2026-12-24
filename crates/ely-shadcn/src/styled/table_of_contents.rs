//! 0177 TableOfContents: the headings of a long page, indented by depth, the one in view marked.

use nsh_core::{element::linked_signal, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::state_transition,
    styled::{look::{ringed, says, told}, nav_bar::Glide, text::typeset},
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`TableOfContents`]; `rail` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TableOfContentsVariant {
    /// A line down the side, darker beside the heading in view.
    #[default]
    Rail,
    /// Section numbers before the headings, the one in view shaded.
    Numbered,
}

/// The props of [`TableOfContents`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableOfContentsProps {
    /// The title over the list; screen readers name the list by it.
    pub title: Prop<SharedString>,
    /// The headings of the page.
    #[prop(default)]
    pub headings: Prop<Vec<SharedString>>,
    /// The depth of each heading, 0 for the top level and 5 for the deepest; missing ones are 0.
    #[prop(default)]
    pub levels: Prop<Vec<u32>>,
    /// The index of the heading in view.
    #[prop(default)]
    pub current: Prop<u32>,
    /// What screen readers say for the heading in view, `{heading}` its words; empty says the words.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TableOfContentsVariant>,
}

/// What a [`TableOfContents`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TableOfContentsEvent {
    /// A heading was chosen: its index.
    #[args(index)]
    Jump(u32),
}

/// The deepest level, as in HTML's six headings.
const DEEPEST: u32 = 5;

/// The depth of heading `i`.
fn depth(levels: &[u32], i: usize) -> u32 {
    levels.get(i).copied().unwrap_or_default().min(DEEPEST)
}

/// The section number of each heading: `1`, `1.1`, `1.2`, `2`; a level left out counts as one.
fn numbers(count: usize, levels: &[u32]) -> Vec<SharedString> {
    let mut counters = Vec::<u32>::new();
    let number = |i: usize| {
        let depth = depth(levels, i) as usize;
        counters.truncate(depth + 1);
        let new = counters.len() <= depth;
        counters.resize(depth + 1, 1);
        if !new {
            counters[depth] += 1;
        }
        counters.iter().map(ToString::to_string).collect::<Vec<_>>().join(".").into()
    };
    (0..count).map(number).collect()
}

/// Links to the headings; the mark on the line springs to the one in view.
#[component]
pub fn TableOfContents(props: TableOfContentsProps, cx: Scope<TableOfContentsEvent>) -> impl IntoElement {
    let numbered = move || props.variant.get() == TableOfContentsVariant::Numbered;
    let current = linked_signal(move || props.current.get() as usize);
    let listed = told(props.headings);
    let mark = Glide::new(move || Some(current.get()).filter(|at| listed.with(|l| l.contains(at))));
    let numbers = computed(move || {
        let levels = props.levels.with(|levels| listed.with(|l| l.iter().map(|i| depth(levels, *i)).collect::<Vec<_>>()));
        numbers(levels.len(), &levels)
    });
    let item = move |index: ReadSignal<usize>, place: ReadSignal<usize>| {
        let i = index.get_untracked();
        let here = move || current.get() == i;
        let name = move || props.headings.with(|t| t.get(i).cloned().unwrap_or_default());
        let depth = move || props.levels.with(|l| depth(l, i)) as f32;
        let link = nsh_base::link()
            .accessibility_label(move || Some(if here() && props.label.with(|l| says(l)) { SharedString::from(props.label.with(|l| l.replace("{heading}", &name()))) } else { name() }))
            .current(here)
            .on_press(move || {
                current.set(i);
                cx.emit(TableOfContentsEvent::Jump(i as u32));
            })
            .on_layout(move |b: &Bounds<Points>| mark.note(i, b.origin.y, b.size.height))
            .justify_center()
            .min_h(touch_height(text::BODY.line_height + space::S2))
            .py(space::S1)
            .pr(space::S2)
            .pl(move || (if numbered() { space::S2 } else { space::S4 }) + space::S3 * depth())
            .rounded(radius::MD)
            .border(stroke::BORDER)
            .border_color(AdaptiveColor::TRANSPARENT)
            .bg(move || if here() && numbered() { color::accent() } else { AdaptiveColor::TRANSPARENT })
            .text_color(move || if here() { color::foreground() } else { color::muted_foreground() })
            .hover(|s| s.text_color(color::foreground))
            .focus_visible(ringed)
            .child(
                view()
                    .flex_row()
                    .gap(space::S2)
                    .child(dynamic(move || numbered().then(|| typeset(text(move || numbers.with(|n| n.get(place.get()).cloned().unwrap_or_default())), text::BODY).tabular_nums().text_color(color::muted_foreground))))
                    .child(typeset(text(name), text::BODY).flex_1().style_when(here, |s| s.font_weight(FontWeight(text::LABEL.weight)))),
            );
        state_transition(link)
    };
    view()
        .role(AccessibilityRole::Navigation)
        .label(props.title)
        .w_full()
        .gap(space::S2)
        .child(typeset(text(props.title), text::LABEL).style_when(numbered, |s| s.px(space::S2 + stroke::BORDER)).text_color(color::foreground))
        .child(
            view()
                .relative()
                .child(dynamic(move || (!numbered()).then(|| view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(stroke::BORDER).bg(color::border))))
                .child(each(move || listed.get(), |i: &usize| *i, item))
                .child(dynamic(move || (!numbered()).then(|| mark.down(view().left(space::S0).w(stroke::LINE).rounded(radius::FULL).bg(color::foreground))))),
        )
}

#[cfg(test)]
mod tests {
    use super::{DEEPEST, numbers};

    #[test]
    fn numbers_of_any_levels_are_unique_in_order_and_no_deeper_than_six() {
        let mut seed = 7_u32;
        for count in 0..60 {
            let levels = (0..count / 2 * 2).map(|_| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                if seed >> 28 == 0 { u32::MAX } else { seed >> 29 }
            });
            let levels = levels.collect::<Vec<_>>();
            let parts = numbers(count, &levels).iter().map(|n| n.split('.').map(|p| p.parse::<u32>().unwrap()).collect::<Vec<_>>()).collect::<Vec<_>>();
            assert_eq!(parts.len(), count);
            assert!(parts.windows(2).all(|two| two[0] < two[1]), "{levels:?}: {parts:?}");
            assert!(parts.iter().enumerate().all(|(i, p)| p.len() == levels.get(i).map_or(0, |l| (*l).min(DEEPEST)) as usize + 1), "{levels:?}: {parts:?}");
        }
    }
}
