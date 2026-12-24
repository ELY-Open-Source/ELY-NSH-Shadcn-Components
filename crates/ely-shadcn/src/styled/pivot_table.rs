//! 0145 PivotTable: values crossed by two fields with their totals, sorted by any column, each cell tinted by its size if wanted.

use nsh_core::prelude::*;

use crate::{
    NumberRange, Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        data_table::{PAD, follow, frame, hovered, rail, ringed_inside, sort_mark},
        icon::side,
        look::{named, says},
        stat_card::spoken,
        text::{measure, typeset},
    },
    tokens::{color, opacity, size, space, stroke, text},
};

/// The look of a [`PivotTable`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PivotTableVariant {
    /// The numbers alone.
    #[default]
    Default,
    /// Each cell tinted by its share of the largest value.
    Heat,
}

/// The props of [`PivotTable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PivotTableProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The field down the side, named in the corner.
    #[prop(default)]
    pub row_field: Prop<SharedString>,
    /// The field across the top, named in the corner.
    #[prop(default)]
    pub column_field: Prop<SharedString>,
    /// The names of the rows.
    #[prop(default)]
    pub rows: Prop<Vec<SharedString>>,
    /// The names of the columns.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// The values: a list per row, a number per column; one left out counts as 0.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The title of the totals' row and column.
    #[prop(default)]
    pub total: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PivotTableVariant>,
}

/// What a [`PivotTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PivotTableEvent {
    /// A row was pressed: its index in `rows`.
    Select(u32),
}

/// The tint of the largest value.
const PEAK: f32 = opacity::DISABLED;

/// The totals' column where the table is sorted by it, whatever the number of columns.
const TOTAL: usize = usize::MAX;

/// The base numbers are written in.
const TEN: f64 = 10.0;

/// The greatest finite value, 0 at least.
fn greatest(values: &[Vec<f64>]) -> f64 {
    values.iter().flatten().copied().filter(|v| v.is_finite()).fold(0.0, f64::max)
}

/// The part of `peak` that `value` is, 0 to 1; one that is no number has none.
fn part(value: f64, peak: f64) -> f32 {
    if peak > 0.0 && !value.is_nan() { (value / peak).clamp(0.0, 1.0) as f32 } else { 0.0 }
}

/// A column's title sorts the rows by it, the greatest first; again turns the order, a third time gives the app's back.
#[component]
pub fn PivotTable(props: PivotTableProps, cx: Scope<PivotTableEvent>) -> impl IntoElement {
    let sort = signal(None::<(usize, bool)>);
    let picked = signal(None::<usize>);
    let across = computed(move || props.columns.with(Vec::len));
    let down = computed(move || props.rows.with(Vec::len));
    let value = move |r: usize, c: usize| props.values.with(|v| v.get(r).and_then(|row| row.get(c)).copied().unwrap_or(0.0));
    let titled = stored(props.columns.get_untracked());
    effect(move || {
        let (now, summed) = (props.columns.get(), says(&props.total.get()));
        let before = titled.replace(now.clone());
        let Some((c, ascending)) = sort.get_untracked() else { return };
        let place = if c == TOTAL { summed.then_some(c) } else { follow(&before, &now, c) };
        if place != Some(c) {
            sort.set(place.map(|c| (c, ascending)));
        }
    });
    let row_sum = move |r: usize| (0..across.get()).map(|c| value(r, c)).sum::<f64>();
    let column_sum = move |c: usize| (0..down.get()).map(|r| value(r, c)).sum::<f64>();
    // The numbers of a row, its total after them.
    let of_row = move |r: usize, c: usize| if c == across.get() { row_sum(r) } else { value(r, c) };
    let of_foot = move |c: usize| if c == across.get() { (0..across.get()).map(column_sum).sum() } else { column_sum(c) };
    let listed = computed(move || (0..down.get()).map(|r| (0..across.get()).map(|c| value(r, c)).collect()).collect::<Vec<Vec<f64>>>());
    let peak = computed(move || listed.with(|v| greatest(v)));
    // Every number is written with the decimals the longest value needs, so that their points line up.
    let scale = computed(move || {
        let places = |v: &f64| NumberRange::default().show(*v).split_once('.').map_or(0, |(_, places)| places.len() as i32);
        let most = listed.with(|v| v.iter().flatten().map(places).max().unwrap_or(0));
        NumberRange::new(0.0, 0.0, TEN.powi(-most))
    });
    let shown = move |v: f64| scale.with(|s| s.show(v));
    let order = computed(move || {
        let mut order: Vec<usize> = (0..down.get()).collect();
        if let Some((c, ascending)) = sort.get() {
            let c = if c == TOTAL { across.get() } else { c };
            order.sort_by(|&a, &b| if ascending { of_row(a, c).total_cmp(&of_row(b, c)) } else { of_row(b, c).total_cmp(&of_row(a, c)) });
        }
        order
    });
    let column = move |c: usize| if c == across.get() { TOTAL } else { c };
    let press = move |c: usize| {
        sort.update(|s| {
            *s = match *s {
                Some((at, false)) if at == c => Some((c, true)),
                Some((at, true)) if at == c => None,
                _ => Some((c, false)),
            }
        })
    };
    let corner = move || SharedString::from([props.row_field.get(), props.column_field.get()].iter().filter(|f| says(f)).map(|f| f.as_ref()).collect::<Vec<&str>>().join(" / "));
    let title = move |c: usize| if c == across.get() { props.total.get() } else { props.columns.with(|t| t.get(c).cloned().unwrap_or_default()) };
    let name = move |r: usize| props.rows.with(|rows| rows.get(r).cloned().unwrap_or_default());
    let name_w = computed(move || {
        let names = props.rows.with(|r| r.iter().map(|n| measure(n, text::LABEL)).fold(0.0_f32, f32::max));
        (names.max(measure(&corner(), text::LABEL)).max(measure(&props.total.get(), text::LABEL)) + PAD.0 * 2.0).ceil()
    });
    let cell_w = computed(move || {
        let numbers = (0..=across.get()).flat_map(|c| (0..down.get()).map(move |r| of_row(r, c)).chain([of_foot(c)]));
        let widest = numbers.map(|v| measure(&shown(v), text::LABEL)).fold(0.0_f32, f32::max);
        let titles = (0..=across.get()).map(|c| measure(&title(c), text::LABEL) + space::S1.0 + side(Size::Small).0).fold(widest, f32::max);
        (titles + PAD.0 * 2.0).ceil()
    });
    let height = touch_height(size::CONTROL_LARGE);
    let place = |width: Memo<f32>| view().relative().flex_grow(1.0).basis(move || px(width.get())).justify_center();
    let headed = move |words: Prop<SharedString>| place(name_w).child(named(move || words.get(), move || typeset(text(words), text::LABEL).number_of_lines(1).px(PAD)));
    let numbered = move |number: Text, tint: Option<View>| place(cell_w).children(tint).child(number.number_of_lines(1).px(PAD).text_right().tabular_nums());
    let titles = dynamic(move || {
        let titles = (0..=across.get()).map(|c| {
            if !says(&title(c)) {
                return place(cell_w).into_element();
            }
            let by = move || sort.get().filter(|(at, _)| *at == column(c)).map(|(_, up)| up);
            let button = nsh_base::button()
                .accessibility_label(move || Some(title(c)))
                .selected(move || by().is_some())
                .on_press(move || press(untracked(|| column(c))))
                .group()
                .flex_grow(1.0)
                .basis(move || px(cell_w.get()))
                .flex_row_reverse()
                .items_center()
                .gap(space::S1)
                .px(PAD)
                .hover(|s| s.bg(|| hovered(false)))
                .focus_visible(ringed_inside)
                .child(typeset(text(move || title(c)).number_of_lines(1), text::LABEL))
                .child(sort_mark(by));
            state_transition(button).into_element()
        });
        titles.collect::<Vec<_>>()
    });
    let line = || view().flex_row().px(space::S1);
    let head = line()
        .h(height + stroke::BORDER)
        .border_b(stroke::BORDER)
        .border_color(color::border)
        .child(headed(Prop::bind(corner)))
        .child(titles);
    let row = move |r: ReadSignal<usize>, _: ReadSignal<usize>| {
        let r = r.get_untracked();
        let on = move || picked.get() == Some(r);
        let numbers = move |r: usize| SharedString::from((0..=across.get()).map(|c| spoken([title(c), shown(of_row(r, c)).into()])).collect::<Vec<_>>().join(", "));
        let cells = dynamic(move || {
            let cells = (0..=across.get()).map(|c| {
                let total = c == across.get();
                let share = move || if props.variant.get() == PivotTableVariant::Heat && !total { part(value(r, c), peak.get()) } else { 0.0 };
                let tint = view().absolute().inset(space::S0).bg(move || color::chart_1().opacity(share() * PEAK));
                numbered(typeset(text(move || shown(of_row(r, c))), if total { text::LABEL } else { text::BODY }), Some(tint))
            });
            cells.collect::<Vec<_>>()
        });
        let button = nsh_base::button()
            .accessibility_label(move || Some(if says(&name(r)) { name(r) } else { numbers(r) }))
            .accessibility_description(move || if says(&name(r)) { numbers(r) } else { SharedString::default() })
            .selected(on)
            .on_press(move || {
                picked.set(Some(r));
                cx.emit(PivotTableEvent::Select(r as u32));
            })
            .relative()
            .flex_row()
            .h(height)
            .px(space::S1)
            .border_b(stroke::BORDER)
            .border_color(color::border)
            .bg(move || if on() { color::muted() } else { AdaptiveColor::TRANSPARENT })
            .hover(move |s| s.bg(move || hovered(on())))
            .focus_visible(ringed_inside)
            .child(rail(on))
            .child(headed(Prop::bind(move || name(r))))
            .child(cells);
        state_transition(button)
    };
    let foot = line().h(height).bg(|| hovered(false)).child(headed(props.total)).child(dynamic(move || {
        let sums = (0..=across.get()).map(|c| numbered(typeset(text(move || shown(of_foot(c))), text::LABEL), None));
        sums.collect::<Vec<_>>()
    }));
    let viewport = signal(0.0_f32);
    let whole = move || px(viewport.get().max(name_w.get() + cell_w.get() * (across.get() + 1) as f32 + space::S1.0 * 2.0));
    frame(view())
        .w_full()
        .role(AccessibilityRole::Table)
        .label(props.label)
        .child(scroll().horizontal().on_layout(move |b: &Bounds<Points>| viewport.set(b.size.width.0)).child(view().w(whole).child(head).child(each(order, |r: &usize| *r, row)).child(foot)))
}

#[cfg(test)]
mod tests {
    use super::{greatest, part};

    #[test]
    fn a_value_that_is_no_number_or_endless_leaves_the_tint_of_the_others() {
        let odd = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::MAX, -4.0, 0.0, 10.0];
        for a in odd {
            for b in odd {
                assert!((0.0..=1.0).contains(&part(a, greatest(&[vec![a, b]]))), "{a} {b}");
            }
        }
        let peak = greatest(&[vec![f64::NAN, f64::INFINITY], vec![5.0, 10.0]]);
        assert_eq!((part(5.0, peak), part(10.0, peak), part(f64::INFINITY, peak)), (0.5, 1.0, 1.0));
    }
}
