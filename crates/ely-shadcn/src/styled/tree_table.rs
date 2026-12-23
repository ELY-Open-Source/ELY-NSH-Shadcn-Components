//! 0144 TreeTable: an outline of rows with columns that fold under their parents (reference image 7 ORDERBOOKLADDER, image 2 channel strips).

use nsh_base::{TreeEntry, TreeItem};
use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_height,
    motion::duration,
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        select::{ROW, row},
        text::{measure, typeset},
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`TreeTable`]; `table` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TreeTableVariant {
    /// A header of column titles over ruled rows in a frame.
    #[default]
    Table,
    /// Alias 0150 Tree: the first column alone, indented on guide rules, no header.
    Outline,
}

/// The props of [`TreeTable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TreeTableProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The column titles; the first is the outline's.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// The rows in outline order, one text per column.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each row's depth: 0 at the top, one more under the row above it.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TreeTableVariant>,
}

/// What a [`TreeTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TreeTableEvent {
    /// A row was selected: its index in `rows`.
    Select(u32),
}

/// Rows shown before the table scrolls.
const ROWS: f32 = 8.0;
/// A folder chevron's turn by its row's state.
const FOLD: &str = "group-aria-expanded:rotate-90";

/// The items of `names` nested by `depths`, each with its row index as id.
fn outline(names: &[SharedString], depths: &[u32]) -> Vec<TreeItem> {
    fn take(names: &[SharedString], depths: &[u32], at: &mut usize, depth: u32) -> Vec<TreeItem> {
        let mut items = Vec::new();
        while *at < names.len() && depths.get(*at).copied().unwrap_or(0) >= depth {
            let here = *at;
            *at += 1;
            let children = take(names, depths, at, depth + 1);
            items.push(TreeItem::new(here.to_string(), names[here].clone()).children(children));
        }
        items
    }
    let mut at = 0;
    take(names, depths, &mut at, 0)
}

/// The ids of every row with rows under it.
fn folders(depths: &[u32]) -> Vec<SharedString> {
    depths.windows(2).enumerate().filter(|(_, d)| d[1] > d[0]).map(|(i, _)| SharedString::from(i.to_string())).collect()
}

/// A tree of rows with column cells; the chevron turns as a row folds and the rows under it move with a spring.
#[component]
pub fn TreeTable(props: TreeTableProps, cx: Scope<TreeTableEvent>) -> impl IntoElement {
    let outline_only = move || props.variant.get() == TreeTableVariant::Outline;
    let items = computed(move || props.rows.with(|rows| {
        let names: Vec<SharedString> = rows.iter().map(|r| r.first().cloned().unwrap_or_default()).collect();
        props.depths.with(|d| outline(&names, d))
    }));
    let cell = move |r: usize, c: usize| props.rows.with(|rows| rows.get(r).and_then(|row| row.get(c)).cloned().unwrap_or_default());
    let extra = move || if outline_only() { 0 } else { props.columns.with(Vec::len).saturating_sub(1) };
    let line = touch_height(size::CONTROL);
    let need = computed(move || {
        props.rows.with(|rows| {
            props.depths.with(|depths| {
                (0..=extra())
                    .map(|c| {
                        let head = props.columns.with(|t| t.get(c).map_or(0.0, |t| measure(t, text::LABEL)));
                        let body = rows.iter().enumerate().map(|(r, row)| match (c, row.get(c)) {
                            (_, None) => 0.0,
                            (0, Some(v)) => measure(v, text::LABEL) + space::S4.0 * (depths.get(r).copied().unwrap_or(0) as f32 + 1.0) + space::S1.0,
                            (_, Some(v)) => measure(v, text::BODY),
                        });
                        body.fold(head, f32::max).ceil()
                    })
                    .collect::<Vec<f32>>()
            })
        })
    });
    let least = move |c: usize| px(need.with(|n| n.get(c).copied().unwrap_or(0.0)));
    let viewport = signal(0.0_f32);
    let width = move || px(viewport.get().max(need.with(|n| n.iter().sum::<f32>()) + space::S2.0 * extra() as f32 + space::S3.0 * 2.0));
    let head = dynamic(move || {
        (!outline_only()).then(|| {
            view()
                .flex_row()
                .h(line)
                .items_center()
                .gap(space::S2)
                .px(space::S3)
                .bg(color::muted)
                .border_b(stroke::BORDER)
                .border_color(color::foreground)
                .children(props.columns.with(|columns| {
                    columns
                        .iter()
                        .enumerate()
                        .map(|(c, title)| {
                            typeset(text(title.clone()), text::LABEL)
                                .flex_grow(if c == 0 { 2.0 } else { 1.0 })
                                .basis(space::S0)
                                .min_w(move || least(c))
                                .uppercase()
                                .number_of_lines(1)
                                .map(|t| if c == 0 { t.text_left() } else { t.text_right() })
                                .text_color(color::muted_foreground)
                        })
                        .collect::<Vec<_>>()
                }))
        })
    });
    let tree = nsh_base::tree()
        .items(items)
        .default_expanded(move || props.depths.with(|d| folders(d)))
        .reveal(true)
        .accessibility_label(move || Some(props.label.get()))
        .h(line * ROWS)
        .item_class(Some(SharedString::from(format!("group {ROW}"))))
        // A column: the rendered row inside the item's wrappers stretches to its width, so the cells share it.
        .item_style(move |s| row(s, Size::Default).flex_col().items_stretch().justify_center())
        .render_item(move |e: &TreeEntry| {
            let at: usize = e.id.parse().unwrap_or(0);
            let depth = e.depth as f32;
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .w_full()
                .child(
                    view()
                        .relative()
                        .flex_row()
                        .items_center()
                        .gap(space::S1)
                        .flex_grow(2.0)
                        .basis(space::S0)
                        .min_w(move || least(0))
                        .pl(space::S4 * depth)
                        .child(
                            view()
                                .w(space::S4 * depth)
                                .h(line)
                                .absolute()
                                .left(space::S0)
                                .border_r(move || if depth > 0.0 { stroke::HAIRLINE } else { space::S0 })
                                .border_color(color::border),
                        )
                        .child(if e.folder {
                            view()
                                .app_class(Some(SharedString::from(FOLD)))
                                .transition_transform()
                                .duration(duration(motion::FAST))
                                .child(icon().glyph(IconGlyph::ArrowRight).variant(IconVariant::Muted).size(Size::Small))
                                .into_element()
                        } else {
                            view().w(space::S4).h(stroke::HAIRLINE).bg(color::border).into_element()
                        })
                        .child(typeset(text(e.label.clone()), text::LABEL).uppercase().number_of_lines(1).min_w(space::S0)),
                )
                .children((0..extra()).map(move |c| typeset(text(cell(at, c + 1)), text::BODY).flex_1().basis(space::S0).min_w(move || least(c + 1)).text_right().number_of_lines(1)))
        })
        .on_selected_change(move |id: &SharedString| {
            if let Ok(at) = id.parse::<u32>() {
                cx.emit(TreeTableEvent::Select(at));
            }
        });
    view()
        .w_full()
        .rounded(radius::MICRO)
        .border(move || if outline_only() { space::S0 } else { stroke::BORDER })
        .border_color(color::foreground)
        .bg(color::card)
        .overflow_hidden()
        .child(scroll().horizontal().on_layout(move |frame: &Bounds<Points>| viewport.set(frame.size.width.0)).child(view().w(width).child(head).child(tree)))
}
