//! 0299 StickyHeader: a sectioned directory whose section heads pin to the top while their rows pass under; a pinned head lights its lamp and drops a rule, and a numbered rail jumps between sections (reference image 4 rule bands, image 2 LED rail).

use nsh_core::prelude::*;

use crate::{
    adaptive::{touch_height, touch_slop},
    motion::state_transition,
    styled::text::typeset,
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`StickyHeader`]; `band` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum StickyHeaderVariant {
    /// Section heads are ink bands.
    #[default]
    Band,
    /// Section heads are background strips over a heavy rule.
    Rule,
}

/// The props of [`StickyHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StickyHeaderProps {
    /// What screen readers call the directory.
    pub label: Prop<SharedString>,
    /// Each section's name.
    #[prop(default)]
    pub sections: Prop<Vec<SharedString>>,
    /// How many rows each section holds, in order.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// The rows, section after section.
    #[prop(default)]
    pub rows: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<StickyHeaderVariant>,
}

/// What a [`StickyHeader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StickyHeaderEvent {
    /// A row was pressed: its index in `rows`.
    #[args(index)]
    Select(u32),
}

/// One list item: a section head or a row, with its index.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Item {
    Head(usize),
    Row(usize),
}

/// The list pins heads natively; each head's lamp follows the scroll offset with no engine work per frame.
#[component]
pub fn StickyHeader(props: StickyHeaderProps, cx: Scope<StickyHeaderEvent>) -> impl IntoElement {
    let band = move || props.variant.get() == StickyHeaderVariant::Band;
    let (head_h, row_h) = (touch_height(size::CONTROL), touch_height(size::CONTROL_LARGE));
    let items = computed(move || {
        let counts = props.counts.get();
        let mut out = Vec::new();
        let mut row = 0;
        for s in 0..props.sections.with(Vec::len) {
            out.push(Item::Head(s));
            for _ in 0..counts.get(s).copied().unwrap_or_default() {
                out.push(Item::Row(row));
                row += 1;
            }
        }
        out
    });
    let y = animated_value(0.0);
    let rows = element_ref();
    let top = move |at: usize| items.with(|it| it[..at].iter().map(|i| if matches!(i, Item::Head(_)) { head_h.0 } else { row_h.0 }).sum::<f32>());
    let head = move |s: usize, at: usize| {
        let pinned = y.interpolate(&[top(at) - 1.0, top(at)], &[0.0, 1.0]);
        let name = move || props.sections.with(|n| n.get(s).cloned().unwrap_or_default());
        let fore = move || if band() { color::inverse_foreground() } else { color::foreground() };
        view()
            .accessible(true)
            .role(AccessibilityRole::Header)
            .label(name)
            .flex_row()
            .items_center()
            .gap(space::S2)
            .h(head_h)
            .pl(space::S4)
            .pr(space::S8)
            .bg(move || if band() { color::inverse() } else { color::background() })
            .border_b(move || if band() { space::S0 } else { stroke::FOCUS })
            .border_color(color::foreground)
            .child(view().size(space::S2).bg(color::signal).bind_opacity(&pinned.interpolate(&[0.0, 1.0], &[0.2, 1.0])))
            .child(typeset(text(format!("{:02}", s + 1)), text::MICRO).text_color(fore))
            .child(typeset(text(name), text::LABEL).flex_1().text_color(fore))
            .child(typeset(text(move || props.counts.with(|c| c.get(s).copied().unwrap_or_default()).to_string()), text::MICRO).text_color(fore))
            .child(view().absolute().left(space::S0).right(space::S0).bottom(-space::S1).h(space::S1).bg(color::hatch).bind_opacity(&pinned))
    };
    let row = move |r: usize| {
        let line = move || props.rows.with(|v| v.get(r).cloned().unwrap_or_default());
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(line()))
            .on_press(move || cx.emit(StickyHeaderEvent::Select(r as u32)))
            .flex_row()
            .items_center()
            .gap(space::S3)
            .h(row_h)
            .pl(space::S4)
            .pr(space::S8)
            .border_b(stroke::HAIRLINE)
            .border_color(color::border)
            .bg(color::card)
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(view().w(stroke::BORDER).h(space::S4).bg(color::border))
            .child(typeset(text(line), text::BODY).flex_1().number_of_lines(1).text_color(color::card_foreground))
    };
    let directory = move || {
        let heads: Vec<usize> = items.with(|it| it.iter().enumerate().filter(|(_, i)| matches!(i, Item::Head(_))).map(|(at, _)| at).collect());
        list(move || items.with(Vec::len), move |p: Position| match items.with(|it| it.get(p.index()).copied()) {
            Some(Item::Head(s)) => head(s, p.index()).into_element(),
            Some(Item::Row(r)) => row(r).into_element(),
            None => view().into_element(),
        })
        .sticky_header_indices(heads)
        .scroll_value(&y)
        .element_ref(&rows)
        .estimated_item_size(row_h)
        .size_full()
        .into_element()
    };
    let jump = move |s: usize| {
        let at = items.with(|it| it.iter().position(|i| *i == Item::Head(s)).unwrap_or_default());
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(props.sections.with(|n| n.get(s).cloned().unwrap_or_default())))
            .on_press(move || rows.scroll_to_index(at as u32, percentage(0.0), space::S0, !reduce_motion()))
            .hit_slop(move || touch_slop(nsh_core::Size::new(size::CONTROL_SMALL, size::CONTROL_SMALL)))
            .size(size::CONTROL_SMALL)
            .items_center()
            .justify_center()
            .rounded(radius::MICRO)
            .bg(color::card)
            .border(stroke::HAIRLINE)
            .border_color(color::foreground)
            .hover(|s| s.bg(color::foreground).text_color(color::background))
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(typeset(text(format!("{:02}", s + 1)), text::MICRO))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::List)
        .label(props.label)
        .relative()
        .w_full()
        .h(size::CONTROL * 10.0)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::background)
        .overflow_hidden()
        .child(dynamic(directory))
        .child(
            view()
                .absolute()
                .right(space::S2)
                .top(space::S0)
                .bottom(space::S0)
                .justify_center()
                .gap(space::S2)
                .child(dynamic(move || view().gap(space::S2).children((0..props.sections.with(Vec::len)).map(jump)).into_element())),
        )
}
