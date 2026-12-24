//! 0146 List: rows of a title and a line under it on hairlines, the chosen one shaded and checked.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_height,
    motion::{control_transition, state_transition},
    styled::{
        data_table::ringed_inside,
        icon::{IconGlyph, icon},
        look::{named, says, told},
        text::typeset,
    },
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`List`]; `rows` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ListVariant {
    /// The title over its line.
    #[default]
    Rows,
    /// Alias 0147 VirtualList: one-line rows after their six-digit number, for very long lists.
    Index,
}

/// The props of [`List`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The row titles; only the rows near the screen are made.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The line under each title, not shown in the index look; the rows past its end have none.
    #[prop(default)]
    pub descriptions: Prop<Vec<SharedString>>,
    /// Shown while there are no items.
    #[prop(default)]
    pub empty: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ListVariant>,
    /// The row height: 64, 56 or 72 pt, and 40, 32 or 48 pt in the index look.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`List`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ListEvent {
    /// A row was pressed: its index in `items`.
    Select(u32),
}

/// The most rows shown at once.
const VISIBLE: usize = 8;

/// The height of the empty list, in one-line rows.
const EMPTY: f32 = 3.0;

/// A row's height by look and size, 44 pt at least on touch screens.
fn row_height(variant: ListVariant, size: Size) -> Points {
    let line = match size {
        Size::Small => size::CONTROL_SMALL,
        Size::Default => size::CONTROL_LARGE,
        Size::Large => size::HEADER,
    };
    touch_height(if variant == ListVariant::Rows { line + space::S6 } else { line })
}

/// A list that takes the room of its rows, up to eight, and scrolls past them.
#[component]
pub fn List(props: ListProps, cx: Scope<ListEvent>) -> impl IntoElement {
    let selected = signal(None::<u32>);
    let index = move || props.variant.get() == ListVariant::Index;
    let height = move || row_height(props.variant.get(), props.size.get());
    let shown = told(props.items);
    let count = move || shown.with(Vec::len);
    let row = move |at: Position| {
        let source = move || shown.with(|s| s.get(at.index()).copied()).unwrap_or_default();
        let on = move || selected.get() == Some(source() as u32);
        let title = move || props.items.with(|items| items.get(source()).cloned().unwrap_or_default());
        let line = move || if index() { SharedString::default() } else { props.descriptions.with(|d| d.get(source()).cloned().unwrap_or_default()) };
        let hairline = view().absolute().left(space::S3).right(space::S3).bottom(space::S0).h(stroke::BORDER).bg(color::border).style_when(move || at.index() + 1 == count(), |s| s.hidden());
        let check = control_transition(view()).opacity(move || if on() { 1.0_f32 } else { 0.0 }).child(icon().glyph(IconGlyph::Check).size(Size::Small));
        let number = typeset(text(move || format!("{:06}", at.index() + 1)), text::MONO).text_color(color::muted_foreground).style_when(move || !index(), |s| s.hidden());
        let words = view()
            .flex_1()
            .child(typeset(text(title).number_of_lines(1), text::BODY).style_when(move || !index(), |s| s.font_weight(FontWeight(text::LABEL.weight))))
            .child(typeset(text(line).number_of_lines(1), text::BODY).text_color(color::muted_foreground).style_when(move || !says(&line()), |s| s.hidden()));
        let button = nsh_base::button()
            .accessibility_label(move || Some(title()))
            .accessibility_hint(move || Some(line()).filter(|l| says(l)))
            .selected(on)
            .on_press(move || {
                let at = untracked(source) as u32;
                selected.set(Some(at));
                cx.emit(ListEvent::Select(at));
            })
            .relative()
            .flex_row()
            .items_center()
            .gap(space::S3)
            .h(height)
            .px(space::S3)
            .rounded(radius::MD)
            .text_color(color::foreground)
            .bg(move || if on() { color::muted() } else { AdaptiveColor::TRANSPARENT })
            .hover(|s| s.bg(color::muted))
            .focus_visible(ringed_inside)
            .child(hairline)
            .child(number)
            .child(words)
            .child(check);
        state_transition(button)
    };
    nsh_core::element::list(count, row)
        .estimated_item_size(height)
        .empty(view().h(size::CONTROL_LARGE * EMPTY).items_center().justify_center().child(named(move || props.empty.get(), move || typeset(text(props.empty), text::BODY).text_color(color::muted_foreground))))
        .accessible(false)
        .role(AccessibilityRole::List)
        .label(props.label)
        .w_full()
        .h(move || match count() {
            0 => size::CONTROL_LARGE * EMPTY,
            rows => height() * rows.min(VISIBLE) as f32,
        })
}
