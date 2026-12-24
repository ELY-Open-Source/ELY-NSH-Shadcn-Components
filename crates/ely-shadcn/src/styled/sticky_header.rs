//! 0299 StickyHeader: a list in sections whose heads stay at the top until the next one pushes them out, with an index to jump by.

use nsh_core::{ScrollbarSetting, prelude::*};

use crate::{
    adaptive::{touch_height, touch_min},
    motion::state_transition,
    styled::{look::says, pull_to_refresh::focus_frame, text::typeset},
    tokens::{TypeStyle, color, radius, size, space, stroke, text},
};

/// The look of a [`StickyHeader`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum StickyHeaderVariant {
    /// The heads are shaded bands.
    #[default]
    Default,
    /// The heads stand on the page over a rule.
    Line,
}

/// The props of [`StickyHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StickyHeaderProps {
    /// What screen readers call the list.
    pub label: Prop<SharedString>,
    /// The sections' names; the index shows the first letter of each. A section without one has no head, only its rows.
    #[prop(default)]
    pub sections: Prop<Vec<SharedString>>,
    /// How many of `rows` each section takes, in the same order; its head counts those it shows.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// The rows, section after section; an empty text is left out.
    #[prop(default)]
    pub rows: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<StickyHeaderVariant>,
}

/// What a [`StickyHeader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StickyHeaderEvent {
    /// A row was pressed: its index in `rows`. Without a handler the rows are no buttons.
    #[args(index)]
    Select(u32),
}

/// A line of the list: a section's head, or a row with its section, by their indexes.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Line {
    Head(usize),
    Row(usize, usize),
}

/// The height of a head.
const HEAD: Points = size::CONTROL_SMALL;

/// Further past an end than the list is ever pulled.
const PAST: f32 = space::S16.0 * 16.0;

/// Fills its frame and scrolls in it; the index marks the section at the top, natively with the scroll.
#[component]
pub fn StickyHeader(props: StickyHeaderProps, cx: Scope<StickyHeaderEvent>) -> impl IntoElement {
    let row_height = touch_height(size::CONTROL_LARGE);
    let name = move |s: usize| props.sections.with(|n| n.get(s).cloned()).unwrap_or_default();
    let held = move |s: usize| props.counts.with(|c| c.get(s).copied()).unwrap_or_default();
    let lines = computed(move || {
        let mut rows = 0..props.rows.with(Vec::len);
        let head = |s: usize| says(&name(s)).then_some(Line::Head(s));
        let written = |r: &usize| props.rows.with(|rows| says(&rows[*r]));
        (0..props.sections.with(Vec::len)).flat_map(|s| head(s).into_iter().chain(rows.by_ref().take(held(s) as usize).filter(written).map(move |r| Line::Row(r, s))).collect::<Vec<_>>()).collect::<Vec<_>>()
    });
    // The sections with a head, which are those of the index.
    let heads = computed(move || lines.with(|l| l.iter().filter_map(|i| if let Line::Head(s) = i { Some(*s) } else { None }).collect::<Vec<_>>()));
    let line_of = move |s: usize| lines.with(|l| l.iter().position(|i| *i == Line::Head(s))).unwrap_or_default();
    let under = move |s: usize| lines.with(|l| l.iter().filter(|i| matches!(i, Line::Row(_, of) if *of == s)).count());
    let length = move |until: usize| lines.with(|l| l[..until].iter().map(|i| if matches!(i, Line::Head(_)) { HEAD.0 } else { row_height.0 }).sum::<f32>());
    let (y, list_ref) = (animated_value(0.0), element_ref());
    let small = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };
    let head = move |s: usize| {
        view()
            .role(AccessibilityRole::Header)
            .label(move || name(s))
            .flex_row()
            .items_center()
            .justify_between()
            .gap(space::S2)
            .h(HEAD)
            .pl(space::S4)
            .pr(space::S12)
            .bg(color::muted)
            .border_b(stroke::BORDER)
            .border_color(AdaptiveColor::TRANSPARENT)
            .style_when(move || props.variant.get() == StickyHeaderVariant::Line, |s| s.bg(color::background).border_color(color::border))
            .child(typeset(text(move || name(s)).number_of_lines(1), text::LABEL).flex_shrink(1.0).text_color(color::foreground))
            .child(typeset(text(move || under(s).to_string()), text::CAPTION).tabular_nums().text_color(color::muted_foreground))
    };
    let row = move |r: usize| {
        let words = move || props.rows.with(|v| v.get(r).cloned()).unwrap_or_default();
        let line = typeset(text(words).number_of_lines(1), text::BODY).text_color(color::foreground);
        if !cx.has_listeners() {
            return view().h(row_height).justify_center().pl(space::S4).pr(space::S12).bg(color::background).child(line).into_element();
        }
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(words()))
            .on_press(move || cx.emit(StickyHeaderEvent::Select(r as u32)))
            .group()
            .h(row_height)
            .justify_center()
            .pl(space::S4)
            .pr(space::S12)
            .bg(color::background)
            .hover(|s| s.bg(color::accent))
            .child(line)
            .child(focus_frame())
            .into_element()
    };
    let directory = dynamic(move || {
        let heads = heads.get().into_iter().map(line_of).collect::<Vec<_>>();
        list(move || lines.with(Vec::len), move |at: Position| {
            dynamic(move || match lines.with(|l| l.get(at.index()).copied()) {
                Some(Line::Head(s)) => Some(head(s).into_element()),
                Some(Line::Row(r, _)) => Some(row(r)),
                None => None,
            })
        })
        .sticky_header_indices(heads)
        .scroll_value(&y)
        .scrollbar(false)
        .element_ref(&list_ref)
        .estimated_item_size(row_height)
        .size_full()
    });
    let jump = move |place: usize| {
        let s = heads.with(|h| h[place]);
        // A section is the one at the top once its head has pushed half of the one before out.
        let start = |place: usize| match heads.with(|h| h.get(place).copied()) {
            _ if place == 0 => -PAST,
            Some(s) => length(line_of(s)) - HEAD.0 / 2.0,
            None => length(lines.with(Vec::len)) + PAST,
        };
        let (from, to) = (start(place), start(place + 1));
        let here = y.interpolate(&[from - 1.0, from, to - 1.0, to], &[0.0, 1.0, 1.0, 0.0]);
        nsh_base::button()
            .accessibility_label(move || Some(name(s)))
            .on_press(move || list_ref.scroll_to_index(line_of(s) as u32, percentage(0.0), space::S0, !reduce_motion()))
            .group()
            .size(touch_height(space::S6))
            .items_center()
            .justify_center()
            .text_color(color::muted_foreground)
            .hover(|s| s.text_color(color::foreground))
            .child(view().absolute().size(space::S6).rounded(radius::FULL).bg(color::accent).bind_opacity(&here))
            .child(view().absolute().size(space::S6).rounded(radius::FULL).group_focus_visible(|s| s.border(stroke::LINE).border_color(color::ring)))
            .child(typeset(text(move || name(s).chars().next().map(|c| c.to_string()).unwrap_or_default()), small))
    };
    let index = view()
        .absolute()
        .top(space::S0)
        .bottom(space::S0)
        .right(if touch_min() > space::S0 { space::S0 } else { space::S2 })
        .justify_center()
        .pointer_events(PointerEvents::BoxNone)
        .child(scroll().scrollbar(ScrollbarSetting::Hidden).flex_shrink(1.0).child(dynamic(move || (0..heads.with(Vec::len)).map(jump).collect::<Vec<_>>())));
    view()
        .role(AccessibilityRole::List)
        .label(props.label)
        .size_full()
        .min_h(size::CONTROL * 10.0)
        .overflow_hidden()
        .bg(color::background)
        .child(directory)
        .child(index)
}
