//! 0146 List: rows of a title and a line under it, made only near the screen (reference image 2 channel strips, image 7 ORDERBOOKLADDER).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`List`]; `rows` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ListVariant {
    /// Two-line rows: the title over its description.
    #[default]
    Rows,
    /// Alias 0147 VirtualList: one-line rows behind a six-digit index, for very long lists.
    Index,
}

/// The props of [`List`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The row titles.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// A line under each title; fewer than `items` leaves the rest without one.
    #[prop(default)]
    pub descriptions: Prop<Vec<SharedString>>,
    /// Shown while there are no items.
    #[prop(default)]
    pub empty: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ListVariant>,
    /// The row height and type.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`List`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ListEvent {
    /// A row was pressed: its index in `items`.
    Select(u32),
}

/// Rows the list shows at once.
const VISIBLE: f32 = 8.0;

/// A row's height by look and size, at least 44 pt on touch idioms.
fn row_height(variant: ListVariant, size: Size) -> Points {
    let base = match size {
        Size::Small => size::CONTROL_SMALL,
        Size::Default => size::CONTROL,
        Size::Large => size::CONTROL_LARGE,
    };
    touch_height(if variant == ListVariant::Rows { base + size::CONTROL_SMALL } else { base })
}

/// A virtualized list: the pressed row turns muted and a vermilion rail draws down its edge.
#[component]
pub fn List(props: ListProps, cx: Scope<ListEvent>) -> impl IntoElement {
    let selected = signal(None::<u32>);
    let rail = animated_value(0.0);
    let index = move || props.variant.get() == ListVariant::Index;
    let height = move || row_height(props.variant.get(), props.size.get());
    let rows = nsh_core::element::list(move || props.items.with(Vec::len), move |at| {
        let on = move || selected.get() == Some(at.index() as u32);
        let title = move || props.items.with(|items| items.get(at.index()).cloned().unwrap_or_default());
        let line = move || props.descriptions.with(|d| d.get(at.index()).cloned().unwrap_or_default());
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(title()))
            .on_press(move || {
                selected.set(Some(at.index() as u32));
                rail.set(0.0);
                animate(&rail, 1.0, motion::BASE, motion::OUT);
                cx.emit(ListEvent::Select(at.index() as u32));
            })
            .relative()
            .flex_row()
            .items_center()
            .gap(space::S3)
            .h(height)
            .px(space::S3)
            .border_b(stroke::HAIRLINE)
            .border_color(color::border)
            .bg(move || if on() { color::muted() } else { color::card() })
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.bg(color::muted))
            .child(view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(space::S1).bg(color::accent).origin_top().bind_transform(TransformKind::ScaleY, &rail).style_when(move || !on(), |s| s.hidden()))
            .child(typeset(text(move || format!("{:06}", at.index() + 1)), text::BODY).text_color(color::muted_foreground).style_when(move || !index(), |s| s.hidden()))
            .child(
                view()
                    .flex_1()
                    .min_w(space::S0)
                    .child(typeset(text(title), text::LABEL).uppercase().number_of_lines(1).text_color(color::foreground))
                    .child(typeset(text(line), text::BODY).number_of_lines(1).text_color(color::muted_foreground).style_when(move || index() || line().is_empty(), |s| s.hidden())),
            )
    })
    .estimated_item_size(height)
    .empty(typeset(text(props.empty), text::LABEL).p(space::S4).uppercase().text_color(color::muted_foreground))
    .accessible(false)
    .role(AccessibilityRole::List)
    .label(props.label)
    .flex_1();
    view()
        .w_full()
        .h(move || px(height().0 * VISIBLE.min(props.items.with(Vec::len).max(1) as f32)))
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .overflow_hidden()
        .child(rows)
}
