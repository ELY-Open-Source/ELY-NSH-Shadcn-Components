//! 0144 TreeTable: rows that hold rows, folding under a chevron, with columns beside them or alone as an outline.

use nsh_base::{TreeEntry, TreeItem};
use nsh_core::{element::StyleRefinement, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::duration,
    styled::{
        data_table::{PAD, cell_type, figures, frame, row_height},
        icon::{IconGlyph, IconVariant, icon, side},
        look::{faded, says},
        text::{measure, typeset},
    },
    tokens::{color, motion, opacity, radius, size, space, stroke, text},
};

/// The look of a [`TreeTable`]; `table` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TreeTableVariant {
    /// Rows on hairlines under the column titles, in a frame.
    #[default]
    Table,
    /// Alias 0150 Tree: the first column alone, each level indented under a guide.
    Outline,
}

/// The props of [`TreeTable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TreeTableProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The column titles; the first is over the names.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// The rows from top to bottom, one text per column; the first names the row.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each row's depth: 0 at the top, one more than the row that holds it.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TreeTableVariant>,
}

/// What a [`TreeTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TreeTableEvent {
    /// A row was chosen, by a press or the arrow keys: its index in `rows`.
    Select(u32),
}

/// The most rows shown at once.
const VISIBLE: usize = 10;

/// How far each level stands from the one above it.
const INDENT: Points = size::ICON_SMALL;

/// A folder's chevron, turned down while its rows show.
const FOLD: &str = "group-aria-expanded:rotate-90";

/// The colors of a row by state: shaded under a pointer and while chosen, ringed inside its edges by the keyboard.
fn states() -> SharedString {
    format!("group hover:bg-muted/{} selected:bg-muted selected:hover:bg-muted focus-visible:inset-ring-[{}px] focus-visible:inset-ring-ring {}", opacity::VEIL * 100.0, stroke::LINE.0, faded()).into()
}

/// The depth of each of `rows` rows under the rows that hold it: 0 at the top, never more than one below the row before, whatever `given` leaves out or skips.
fn nested(given: &[u32], rows: usize) -> Vec<u32> {
    let mut around = Vec::new();
    (0..rows)
        .map(|i| {
            let depth = given.get(i).copied().unwrap_or(0);
            while around.last().is_some_and(|of| *of >= depth) {
                around.pop();
            }
            around.push(depth);
            around.len() as u32 - 1
        })
        .collect()
}

/// The items of `names` nested by `depths`, each with its row's index as id.
fn outline(names: &[SharedString], depths: &[u32]) -> Vec<TreeItem> {
    fn take(names: &[SharedString], depths: &[u32], at: &mut usize, depth: u32) -> Vec<TreeItem> {
        let mut items = Vec::new();
        while *at < names.len() && depths.get(*at).copied().unwrap_or(0) >= depth {
            let here = *at;
            *at += 1;
            let children = take(names, depths, at, depth + 1);
            // The rows under one that says nothing take its place.
            if says(&names[here]) {
                items.push(TreeItem::new(here.to_string(), names[here].clone()).children(children));
            } else {
                items.extend(children);
            }
        }
        items
    }
    take(names, depths, &mut 0, 0)
}

/// The rows with rows under them, those of `shut` left out.
fn unfolded(depths: &[u32], shut: &[SharedString]) -> Vec<SharedString> {
    depths.windows(2).enumerate().filter(|(_, d)| d[1] > d[0]).map(|(i, _)| SharedString::from(i.to_string())).filter(|id| !shut.contains(id)).collect()
}

/// How many of the rows show, those under a row of `shut` left out.
fn shown(depths: &[u32], names: &[SharedString], shut: &[SharedString]) -> usize {
    let mut under = None;
    (0..names.len())
        .filter(|&i| {
            let depth = depths.get(i).copied().unwrap_or(0);
            if under.is_some_and(|of| depth > of) {
                return false;
            }
            under = (says(&names[i]) && shut.iter().any(|id| **id == *i.to_string())).then_some(depth);
            says(&names[i])
        })
        .count()
}

/// The arrow keys move between the rows and fold them; the rows after a folded one spring to their places.
#[component]
pub fn TreeTable(props: TreeTableProps, cx: Scope<TreeTableEvent>) -> impl IntoElement {
    let table = move || props.variant.get() == TreeTableVariant::Table;
    let line = move || if table() { row_height(Size::Default) } else { touch_height(size::CONTROL_SMALL) };
    let cell = move |r: usize, c: usize| props.rows.with(|rows| rows.get(r).and_then(|row| row.get(c)).cloned().unwrap_or_default());
    let shut = signal(Vec::<SharedString>::new());
    let depths = computed(move || props.depths.with(|d| nested(d, props.rows.with(Vec::len))));
    let extra = move || if table() { props.columns.with(Vec::len).saturating_sub(1) } else { 0 };
    // Each row's first words in a column, which name it to screen readers.
    let names = computed(move || props.rows.with(|rows| rows.iter().map(|r| r.iter().take(extra() + 1).find(|c| says(c)).cloned().unwrap_or_default()).collect::<Vec<_>>()));
    let height = move || {
        let rows = depths.with(|d| shut.with(|shut| names.with(|n| shown(d, n, shut))));
        line() * rows.min(VISIBLE) as f32
    };
    let none = move || names.with(|n| !n.iter().any(|n| says(n)));
    // Each column's least width, and whether it is of numbers.
    let needs = computed(move || {
        let of = |c: usize| {
            props.rows.with(|rows| {
                let indent = |r: usize| if c == 0 { depths.with(|d| d.get(r).copied().unwrap_or(0) + 1) as f32 * INDENT.0 + space::S1.0 } else { 0.0 };
                let head = props.columns.with(|t| t.get(c).map_or(0.0, |t| measure(t, text::LABEL)));
                let widest = rows.iter().enumerate().filter_map(|(r, row)| row.get(c).map(|t| measure(t, cell_type(c)) + indent(r))).fold(head, f32::max);
                ((widest + PAD.0 * 2.0).ceil(), figures(rows.iter().filter_map(|row| row.get(c)).map(|s| s.as_ref())))
            })
        };
        (0..=extra()).map(of).collect::<Vec<_>>()
    });
    let width = move |c: usize| px(needs.with(|n| n.get(c).map_or(0.0, |n| n.0)));
    let right = move |c: usize| needs.with(|n| n.get(c).is_some_and(|n| n.1));
    let head = dynamic(move || {
        table().then(|| {
            let titles = props.columns.with(|t| t.iter().enumerate().map(|(c, title)| view().flex_grow(1.0).basis(move || width(c)).px(PAD).children(says(title).then(|| typeset(text(title.clone()).number_of_lines(1), text::LABEL).style_when(move || right(c), |s| s.text_right())))).collect::<Vec<_>>());
            view().flex_row().items_center().h(line).px(space::S1).border_b(move || if none() { space::S0 } else { stroke::BORDER }).border_color(color::border).children(titles)
        })
    });
    let items = computed(move || names.with(|n| depths.with(|d| outline(n, d))));
    // A column: the row drawn inside the item's wrappers stretches to its width, so that its cells share it.
    let item = move |s: StyleRefinement| {
        s.relative()
            .flex_col()
            .items_stretch()
            .justify_center()
            .h(line)
            .px(move || if table() { space::S1 } else { space::S0 })
            .rounded(move || if table() { radius::NONE } else { radius::MD })
            .border_b(move || if table() { stroke::BORDER } else { space::S0 })
            .border_color(color::border)
    };
    let draw = move |e: &TreeEntry| {
        let at: usize = e.id.parse().unwrap_or_default();
        let guide = move |level: u32| view().absolute().top(space::S0).bottom(space::S0).left(PAD + INDENT * (level as f32 + 0.5)).w(stroke::BORDER).bg(color::border);
        let chevron = view().app_class(Some(SharedString::from(FOLD))).transition_transform().duration(duration(motion::FAST)).child(icon().glyph(IconGlyph::ChevronRight).variant(IconVariant::Muted).size(Size::Small));
        let mark = view().absolute().left(space::S0).top(space::S0).bottom(space::S0).w(stroke::LINE).bg(color::primary).app_class(Some(SharedString::from("opacity-0 group-selected:opacity-100")));
        let depth = e.depth;
        // A row named by a later cell shows that one in its own column.
        let (label, first) = (e.label.clone(), cell(at, 0));
        let words = move || if table() { first.clone() } else { label.clone() };
        let name = view()
            .relative()
            .flex_row()
            .items_center()
            .gap(space::S1)
            .h(line)
            .flex_grow(1.0)
            .basis(move || width(0))
            .pl(PAD + INDENT * depth as f32)
            .pr(PAD)
            .child(dynamic(move || if table() { Vec::new() } else { (0..depth).map(guide).collect() }))
            .child(if e.folder { chevron } else { view().w(side(Size::Small)) })
            .child(typeset(text(words).number_of_lines(1), text::BODY).flex_shrink(1.0).app_class(Some(SharedString::from("group-selected:font-medium"))).style_when(move || table(), |s| s.font_weight(FontWeight(cell_type(0).weight))));
        let cells = dynamic(move || {
            let cells = (1..=extra()).map(|c| typeset(text(move || cell(at, c)).number_of_lines(1), cell_type(c)).flex_grow(1.0).basis(move || width(c)).px(PAD).tabular_nums().style_when(move || right(c), |s| s.text_right()));
            cells.collect::<Vec<_>>()
        });
        view().flex_row().items_center().w_full().child(dynamic(move || table().then(|| mark.clone()))).child(name).child(cells)
    };
    let tree = nsh_base::tree()
        .items(items)
        .expanded(move || Some(depths.with(|d| shut.with(|shut| unfolded(d, shut)))))
        .on_collapse(move |id: &SharedString| shut.update(|s| s.push(id.clone())))
        .on_expand(move |id: &SharedString| shut.update(|s| s.retain(|of| of != id)))
        .reveal(true)
        .accessibility_label(move || Some(props.label.get()))
        .h(height)
        .item_class(Some(states()))
        .item_style(item)
        .render_item(draw)
        .on_selected_change(move |id: &SharedString| {
            if let Ok(at) = id.parse::<u32>() {
                cx.emit(TreeTableEvent::Select(at));
            }
        });
    let viewport = signal(0.0_f32);
    let whole = move || px(viewport.get().max(needs.with(|n| n.iter().map(|n| n.0).sum::<f32>()) + space::S1.0 * 2.0));
    // The hairline of the last row falls outside, where the frame's own line stands.
    let body = view().h(move || if table() && !none() { height() - stroke::BORDER } else { height() }).overflow_hidden().child(tree);
    frame(view())
        .w_full()
        .style_when(move || !table(), |s| s.border(space::S0).rounded(radius::NONE).bg(|| AdaptiveColor::TRANSPARENT))
        .child(scroll().horizontal().on_layout(move |b: &Bounds<Points>| viewport.set(b.size.width.0)).child(view().w(whole).child(head).child(body)))
}

#[cfg(test)]
mod tests {
    use super::{nested, shown, unfolded};

    #[test]
    fn any_depths_nest_with_every_row_in_reach() {
        for code in 0..4_u32.pow(5) {
            let given: Vec<u32> = (0..5).map(|i| code / 4_u32.pow(i) % 4).collect();
            for listed in 0..=5 {
                let depths = nested(&given[..listed], 5);
                assert_eq!(depths.len(), 5);
                assert_eq!(depths[0], 0, "{given:?}");
                assert!(depths.windows(2).all(|d| d[1] <= d[0] + 1), "{given:?}: {depths:?}");
                assert_eq!(nested(&depths, 5), depths, "{given:?}");
                assert_eq!(shown(&depths, &vec!["row".into(); 5], &[]), 5);
                assert_eq!(unfolded(&depths, &[]).len(), depths.windows(2).filter(|d| d[1] == d[0] + 1).count());
            }
        }
        assert_eq!(nested(&[2, 1, 3, 3, 0], 6), [0, 0, 1, 1, 0, 0]);
    }

    #[test]
    fn the_rows_under_a_folded_row_that_lost_its_name_show() {
        let names = |first: &'static str| vec![first.into(), "a".into(), "b".into()];
        assert_eq!(shown(&[0, 1, 0], &names("A"), &["0".into()]), 2);
        assert_eq!(shown(&[0, 1, 0], &names(" "), &["0".into()]), 2);
    }
}
