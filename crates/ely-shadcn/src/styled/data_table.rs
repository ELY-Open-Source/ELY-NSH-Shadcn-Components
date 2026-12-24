//! 0141 DataTable: sortable columns over any number of rows, numbers set to the right, the chosen row shaded and marked.

use std::{cmp::Ordering, collections::HashMap, rc::Rc};

use nsh_core::{TransformKind, element::StyleRefinement, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{control_transition, spring, state_transition},
    styled::{
        icon::{IconGlyph, icon, side},
        look::{named, says},
        text::{measure, typeset},
    },
    tokens::{TypeStyle, color, motion, opacity, radius, size, space, stroke, text},
};

/// The look of a [`DataTable`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DataTableVariant {
    /// Rows on hairlines.
    #[default]
    Default,
    /// Every other row shaded in place of the hairlines.
    Striped,
    /// Alias 0142 VirtualTable: each row's number before its cells, for long feeds.
    Ledger,
}

/// The props of [`DataTable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DataTableProps {
    /// The column titles. A column of numbers, alone or all with one unit, is set to the right and sorts by value; any other reads left and sorts by its text.
    pub columns: Prop<Vec<SharedString>>,
    /// The rows, one text per column; only those near the screen are made.
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// Shown in place of the rows while there are none.
    #[prop(default)]
    pub empty: Prop<SharedString>,
    /// What screen readers hear on a column title, `{column}` the title; empty reads the title alone.
    #[prop(default)]
    pub sort: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DataTableVariant>,
    /// The row height: 40, 32 or 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`DataTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DataTableEvent {
    /// The row at this index of `rows` was pressed.
    Select(u32),
}

/// The type of small headings over fields and groups.
pub(crate) const TITLE: TypeStyle = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };

/// The room on either side of what a cell shows.
pub(crate) const PAD: Points = space::S3;

/// The fill of a row under a pointer: half the shade of a chosen one, which keeps its own.
pub(crate) fn hovered(chosen: bool) -> AdaptiveColor {
    if chosen { color::muted() } else { color::muted().opacity(opacity::VEIL) }
}

/// The most rows shown at once.
const VISIBLE: usize = 10;

/// The height of the empty table, in rows.
const EMPTY: f32 = 3.0;

/// The turn of the sort mark, an arrow drawn pointing right, to point up: the least first.
const UP: f32 = -90.0;

/// The same to point down: the greatest first.
const DOWN: f32 = 90.0;

/// The height of a table's rows at `size`, 44 pt at least on touch screens, where they abut.
pub(crate) fn row_height(size: Size) -> Points {
    touch_height(match size {
        Size::Small => size::CONTROL_SMALL,
        Size::Default => size::CONTROL_LARGE,
        Size::Large => size::HEADER,
    })
}

/// The frame of a table: a card with small corners and no shadow, which clips its rows.
pub(crate) fn frame<E: Styled>(element: E) -> E {
    element.rounded(radius::LG).border(stroke::BORDER).border_color(color::border).bg(color::card).text_color(color::card_foreground).overflow_hidden()
}

/// A row or title with the keyboard focus, ringed inside its edges, as what holds it clips the rest.
pub(crate) fn ringed_inside(style: StyleRefinement) -> StyleRefinement {
    style.inset_ring(stroke::LINE).inset_ring_color(color::ring)
}

/// The mark at the start of a chosen row.
pub(crate) fn rail(on: impl Fn() -> bool + 'static) -> View {
    control_transition(view()).absolute().left(space::S0).top(space::S0).bottom(space::S0).w(stroke::LINE).bg(color::primary).opacity(move || if on() { 1.0_f32 } else { 0.0 })
}

/// The mark of a title that sorts, inside a `group`: an arrow by `order` (`true` the least first) that turns as it does, two chevrons under a pointer while another title sorts.
pub(crate) fn sort_mark(order: impl Fn() -> Option<bool> + Copy + 'static) -> View {
    let angle = animated_value(UP);
    let placed = signal(false);
    effect(move || {
        let Some(up) = order() else {
            placed.set(false);
            return;
        };
        let to = if up { UP } else { DOWN };
        // The arrow turns only from one order to the other: it shows where it points at first.
        if placed.get_untracked() { spring(&angle, to, motion::SNAP) } else { angle.set(to) }
        placed.set(true);
    });
    let layer = || control_transition(view()).absolute().inset(space::S0);
    let offered = move || if order().is_none() { 1.0 } else { 0.0 };
    view()
        .size(side(Size::Small))
        .flex_shrink(0.0)
        .child(
            layer()
                .opacity(move || if is_desktop() { 0.0_f32 } else { offered() })
                .group_hover(move |s| s.opacity(offered))
                .group_focus_visible(move |s| s.opacity(offered))
                .child(icon().glyph(IconGlyph::ChevronsUpDown).size(Size::Small)),
        )
        .child(layer().opacity(move || 1.0 - offered()).child(view().bind_transform(TransformKind::Rotate, &angle).child(icon().glyph(IconGlyph::ArrowRight).size(Size::Small))))
}

/// A cell's number and the unit after it (`42`, `-1,204.5`, `$20`, `84.2 GB`, `12%`), if it reads as one.
pub(crate) fn figure(cell: &str) -> Option<(f64, &str)> {
    let cell = cell.trim();
    let end = cell.rfind(|c: char| c.is_ascii_digit())? + 1;
    let unit = cell[end..].trim_start();
    if !unit.chars().all(|c| c.is_alphabetic() || c == '%') {
        return None;
    }
    let digits: String = cell[..end].chars().filter(|c| !matches!(c, '+' | ',' | '$' | '€' | '£' | '¥')).map(|c| if c == '−' { '-' } else { c }).collect();
    digits.parse().ok().map(|value| (value, unit))
}

/// Whether `cells` all read as numbers of one unit, those without text aside.
pub(crate) fn figures<'a>(cells: impl Iterator<Item = &'a str>) -> bool {
    let mut unit = None;
    for cell in cells.filter(|c| says(c)) {
        match figure(cell) {
            Some((_, of)) if *unit.get_or_insert(of) == of => {}
            _ => return false,
        }
    }
    unit.is_some()
}

/// The order of `rows` by `column`: numbers of the first one's unit by value before texts, texts by their order.
fn sorted(rows: &[Vec<SharedString>], column: usize, ascending: bool) -> Vec<u32> {
    let cells: Vec<&str> = rows.iter().map(|row| row.get(column).map_or("", |s| s.as_ref())).collect();
    let unit = cells.iter().find_map(|c| figure(c)).map(|(_, unit)| unit);
    let numbers: Vec<Option<f64>> = cells.iter().map(|c| figure(c).filter(|(_, of)| Some(*of) == unit).map(|(value, _)| value)).collect();
    let mut order: Vec<u32> = (0..rows.len() as u32).collect();
    order.sort_by(|&a, &b| {
        let (a, b) = if ascending { (a as usize, b as usize) } else { (b as usize, a as usize) };
        match (numbers[a], numbers[b]) {
            (Some(x), Some(y)) => x.total_cmp(&y),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => cells[a].cmp(cells[b]),
        }
    });
    order
}

/// The widths of the characters of a type, each measured once: a long table has too many cells to measure whole.
struct Widths {
    style: TypeStyle,
    ascii: [Option<f32>; 128],
    others: HashMap<char, f32>,
}

impl Widths {
    fn new(style: TypeStyle) -> Self {
        Self { style, ascii: [None; 128], others: HashMap::new() }
    }

    /// The width of `cell` on one line, its digits tabular: each as wide as a zero.
    fn of(&mut self, cell: &str) -> f32 {
        cell.chars().map(|c| self.one(if c.is_ascii_digit() { '0' } else { c })).sum()
    }

    fn one(&mut self, c: char) -> f32 {
        let style = self.style;
        let width = || measure(c.encode_utf8(&mut [0; 4]), style);
        match self.ascii.get_mut(c as usize) {
            Some(known) => *known.get_or_insert_with(width),
            None => *self.others.entry(c).or_insert_with(width),
        }
    }
}

/// A column as its cells need it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Column {
    /// The narrowest that cuts no cell.
    width: f32,
    /// Its cells are numbers.
    figures: bool,
}

/// The type of the cells of column `at`; the first names the row.
pub(crate) fn cell_type(at: usize) -> TypeStyle {
    if at == 0 { text::LABEL } else { text::BODY }
}

/// The columns under `titles`, from every cell of `rows`.
fn columns(titles: &[SharedString], rows: &[Vec<SharedString>]) -> Vec<Column> {
    let of = |(at, title): (usize, &SharedString)| {
        let cells = || rows.iter().filter_map(|row| row.get(at)).map(|s| s.as_ref());
        let mut widths = Widths::new(cell_type(at));
        let head = measure(title, text::LABEL) + space::S1.0 + side(Size::Small).0;
        Column { width: (cells().map(|c| widths.of(c)).fold(head, f32::max) + PAD.0 * 2.0).ceil(), figures: figures(cells()) }
    };
    titles.iter().enumerate().map(of).collect()
}

/// Where title `c` of `before` stands in `now`: a sort goes with the title it is by, and a new one in its place is it under a new name where none of the others moved.
pub(crate) fn follow(before: &[SharedString], now: &[SharedString], c: usize) -> Option<usize> {
    let stays = before.get(c) == now.get(c);
    let moved = if stays { None } else { now.iter().position(|t| Some(t) == before.get(c)) };
    let renamed = || before.len() == now.len() && before.iter().zip(now).all(|(was, is)| was == is || !now.contains(was));
    moved.or((stays || renamed()).then_some(c)).filter(|c| now.get(*c).is_some_and(|t| says(t)))
}

/// A table whose titles sort by their column (press again to reverse); it scrolls sideways once its cells need more than the width given.
#[component]
pub fn DataTable(props: DataTableProps, cx: Scope<DataTableEvent>) -> impl IntoElement {
    let sort = signal(None::<(usize, bool)>);
    let titled = stored(props.columns.get_untracked());
    effect(move || {
        let now = props.columns.get();
        let before = titled.replace(now.clone());
        if let Some((c, ascending)) = sort.get_untracked() {
            let place = follow(&before, &now, c);
            if place != Some(c) {
                sort.set(place.map(|c| (c, ascending)));
            }
        }
    });
    let selected = signal(None::<u32>);
    let list_ref = element_ref();
    let order = computed(move || {
        let across = props.columns.with(Vec::len);
        Rc::new(props.rows.with(|rows| match sort.get() {
            Some((column, ascending)) => sorted(rows, column, ascending),
            None => (0..rows.len() as u32).collect::<Vec<_>>(),
        }.into_iter().filter(|i| rows[*i as usize].iter().take(across).any(|c| says(c))).collect::<Vec<_>>()))
    });
    let count = move || order.with(|o| o.len());
    let height = move || row_height(props.size.get());
    let ledger = move || props.variant.get() == DataTableVariant::Ledger;
    let gutter = computed(move || if ledger() { px((measure(&count().to_string(), text::MONO) + PAD.0 * 2.0).ceil()) } else { space::S0 });
    let needs = computed(move || props.columns.with(|titles| props.rows.with(|rows| columns(titles, rows))));
    let width = move |c: usize| px(needs.with(|n| n.get(c).map_or(0.0, |c| c.width)));
    let right = move |c: usize| needs.with(|n| n.get(c).is_some_and(|c| c.figures));
    let press = move |c: usize| {
        sort.update(|s| {
            *s = match *s {
                Some((at, true)) if at == c => Some((c, false)),
                _ => Some((c, true)),
            }
        });
        list_ref.scroll_to_offset(space::S0, false);
    };
    let title = move |(c, title): (usize, &SharedString)| {
        let by = move || sort.get().filter(|(at, _)| *at == c).map(|(_, up)| up);
        if !says(title) {
            return view().flex_grow(1.0).basis(move || width(c)).into_element();
        }
        let named = title.clone();
        let button = nsh_base::button()
            .accessibility_label(move || props.sort.with(|s| says(s).then(|| s.replace("{column}", &named).into())))
            .selected(move || by().is_some())
            .on_press(move || press(c))
            .group()
            .flex_grow(1.0)
            .basis(move || width(c))
            .flex_row()
            .items_center()
            .gap(space::S1)
            .px(PAD)
            // The mark stands on the inner side of a title over numbers, which ends where they do.
            .style_when(move || right(c), |s| s.flex_row_reverse())
            .hover(|s| s.bg(|| hovered(false)))
            .focus_visible(ringed_inside)
            .child(typeset(text(title.clone()).number_of_lines(1), text::LABEL))
            .child(sort_mark(by));
        state_transition(button).into_element()
    };
    let head = view()
        .flex_row()
        .h(move || height() + stroke::BORDER)
        .px(space::S1)
        .border_b(stroke::BORDER)
        .border_color(color::border)
        .child(view().w(move || gutter.get()))
        .child(dynamic(move || props.columns.with(|c| c.iter().enumerate().map(title).collect::<Vec<_>>())));
    let row = move |at: Position| {
        let index = move || order.with(|o| o.get(at.index()).copied().unwrap_or_default());
        let on = move || selected.get() == Some(index());
        let cell = move |c: usize| props.rows.with(|rows| rows.get(index() as usize).and_then(|row| row.get(c)).cloned().unwrap_or_default());
        let striped = move || props.variant.get() == DataTableVariant::Striped;
        let stripe = move || striped() && at.index() % 2 == 1;
        let fill = move || if on() || stripe() { hovered(on()) } else { AdaptiveColor::TRANSPARENT };
        let number = typeset(text(move || (at.index() + 1).to_string()).number_of_lines(1), text::MONO).px(PAD).w(move || gutter.get()).text_right().tabular_nums().text_color(color::muted_foreground);
        let button = nsh_base::button()
            .selected(on)
            .on_press(move || {
                selected.set(Some(index()));
                cx.emit(DataTableEvent::Select(index()));
            })
            .relative()
            .flex_row()
            .items_center()
            .h(height)
            .px(space::S1)
            .border_b(move || if striped() || at.index() + 1 == count() { space::S0 } else { stroke::BORDER })
            .border_color(color::border)
            .bg(fill)
            .hover(move |s| s.bg(move || hovered(on() || stripe())))
            .focus_visible(ringed_inside)
            .child(rail(on))
            .child(number.style_when(move || !ledger(), |s| s.hidden()))
            .child(dynamic(move || {
                let cells = (0..props.columns.with(Vec::len)).map(|c| {
                    typeset(text(move || cell(c)).number_of_lines(1), cell_type(c))
                        .flex_grow(1.0)
                        .basis(move || width(c))
                        .px(PAD)
                        .tabular_nums()
                        .style_when(move || right(c), |s| s.text_right())
                });
                cells.collect::<Vec<_>>()
            }));
        state_transition(button)
    };
    let viewport = signal(0.0_f32);
    let list = list(count, row)
        .element_ref(&list_ref)
        .estimated_item_size(height)
        // As wide as what is seen of the table, however far its columns reach.
        .empty(view().w(move || px(viewport.get())).h(move || height() * EMPTY).items_center().justify_center().child(named(move || props.empty.get(), move || typeset(text(props.empty), text::BODY).text_color(color::muted_foreground))))
        .h(move || match count() {
            0 => height() * EMPTY,
            rows if rows <= VISIBLE => height() * rows as f32,
            // The hairline of the last row in view falls outside, where the frame's own line stands.
            _ => height() * VISIBLE as f32 - stroke::BORDER,
        })
        .accessible(false)
        .role(AccessibilityRole::List)
        .label(props.label);
    let whole = move || px(viewport.get().max(needs.with(|n| n.iter().map(|c| c.width).sum::<f32>()) + gutter.get().0 + space::S1.0 * 2.0));
    frame(view()).w_full().child(scroll().horizontal().on_layout(move |b: &Bounds<Points>| viewport.set(b.size.width.0)).child(view().w(whole).child(head).child(list)))
}
