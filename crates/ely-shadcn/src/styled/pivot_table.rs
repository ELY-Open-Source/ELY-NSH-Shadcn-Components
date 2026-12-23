//! 0145 PivotTable: values crossed by two fields with totals, sorted by a column, shaded by size (reference image 7 ORDERBOOKLADDER depth bars).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::{measure, typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`PivotTable`]; `heat` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PivotTableVariant {
    /// Each cell tinted vermilion by its share of the largest value.
    #[default]
    Heat,
    /// Plain cells; totals only in ink.
    Plain,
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
    /// The row headers.
    #[prop(default)]
    pub rows: Prop<Vec<SharedString>>,
    /// The column headers.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// The values, one row of `columns.len()` per row.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The title of the totals row and column.
    #[prop(default)]
    pub total: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PivotTableVariant>,
}

/// What a [`PivotTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PivotTableEvent {
    /// A row header was pressed: its index in `rows`.
    Select(u32),
}

/// `v` with no trailing zeros.
fn figure(v: f64) -> String {
    let s = format!("{v:.1}");
    s.strip_suffix(".0").map(str::to_string).unwrap_or(s)
}

/// A cross table: a column title sorts the rows by it (again reverses, a third time restores), the totals follow.
#[component]
pub fn PivotTable(props: PivotTableProps, cx: Scope<PivotTableEvent>) -> impl IntoElement {
    let sort = signal(None::<(usize, bool)>);
    let picked = signal(None::<usize>);
    let heat = move || props.variant.get() == PivotTableVariant::Heat;
    let value = move |r: usize, c: usize| props.values.with(|v| v.get(r).and_then(|row| row.get(c)).copied().unwrap_or(0.0));
    let width = move || props.columns.with(Vec::len);
    let row_sum = move |r: usize| (0..width()).map(|c| value(r, c)).sum::<f64>();
    let column_sum = move |c: usize| (0..props.rows.with(Vec::len)).map(|r| value(r, c)).sum::<f64>();
    let peak = computed(move || props.values.with(|v| v.iter().flatten().copied().fold(0.0_f64, f64::max)));
    let order = computed(move || {
        let mut order: Vec<usize> = (0..props.rows.with(Vec::len)).collect();
        if let Some((c, descending)) = sort.get() {
            let key = |r: usize| if c == width() { row_sum(r) } else { value(r, c) };
            order.sort_by(|&a, &b| if descending { key(b).total_cmp(&key(a)) } else { key(a).total_cmp(&key(b)) });
        }
        order
    });
    let press = move |c: usize| {
        sort.update(|s| {
            *s = match *s {
                Some((at, true)) if at == c => Some((c, false)),
                Some((at, false)) if at == c => None,
                _ => Some((c, true)),
            }
        })
    };
    let least = size::CONTROL.0 * 2.5;
    let cell_w = computed(move || {
        let n_rows = props.rows.with(Vec::len);
        let n_cols = props.columns.with(Vec::len);
        let mut widest = props.columns.with(|t| {
            t.iter()
                .map(|t| measure(&format!("{t} ▼"), text::LABEL))
                .fold(measure(&format!("{} ▼", props.total.get()), text::LABEL), f32::max)
        });
        let mut col_sums = vec![0.0_f64; n_cols];
        let mut grand = 0.0_f64;
        props.values.with(|vals| {
            for r in 0..n_rows {
                let mut r_sum = 0.0_f64;
                for c in 0..n_cols {
                    let v = vals.get(r).and_then(|row| row.get(c)).copied().unwrap_or(0.0);
                    r_sum += v;
                    col_sums[c] += v;
                    widest = widest.max(measure(&figure(v), text::BODY));
                }
                grand += r_sum;
                widest = widest.max(measure(&figure(r_sum), text::LABEL));
            }
        });
        for sum in col_sums {
            widest = widest.max(measure(&figure(sum), text::LABEL));
        }
        widest = widest.max(measure(&figure(grand), text::LABEL));
        px(least.max(widest + space::S2.0 * 2.0 + stroke::HAIRLINE.0).ceil())
    });
    let name_w = computed(move || {
        let rows = props.rows.with(|r| r.iter().map(|n| measure(n, text::LABEL)).fold(0.0_f32, f32::max));
        let corner = measure(&format!("{} / {}", props.row_field.get(), props.column_field.get()), text::MICRO);
        let total = measure(&props.total.get(), text::LABEL);
        px(least.max(rows.max(corner).max(total) + space::S2.0 * 2.0).ceil())
    });
    let head = dynamic(move || {
        let titles: Vec<SharedString> = props.columns.get().into_iter().chain([props.total.get()]).collect();
        view()
            .flex_row()
            .border_b(stroke::BORDER)
            .border_color(color::foreground)
            .child(
                typeset(text(move || format!("{} / {}", props.row_field.get(), props.column_field.get())), text::MICRO)
                    .flex_1()
                    .min_w(move || name_w.get())
                    .p(space::S2)
                    .uppercase()
                    .text_color(color::muted_foreground),
            )
            .children(titles.into_iter().enumerate().map(move |(c, title)| {
                let on = move || sort.get().is_some_and(|(at, _)| at == c);
                let bar = animated_value(if on() { 1.0 } else { 0.0 });
                effect(move || animate(&bar, if on() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
                let mark = move || match sort.get() {
                    Some((at, true)) if at == c => " ▼",
                    Some((at, false)) if at == c => " ▲",
                    _ => "",
                };
                state_transition(nsh_base::button())
                    .accessibility_label(Some(title.clone()))
                    .on_press(move || press(c))
                    .relative()
                    .w(move || cell_w.get())
                    .min_h(touch_height(size::CONTROL))
                    .justify_center()
                    .items_end()
                    .px(space::S2)
                    .border_l(stroke::HAIRLINE)
                    .border_color(color::border)
                    .hover(|s| s.bg(color::muted))
                    .focus_visible(|s| s.bg(color::muted))
                    .child(typeset(text(move || format!("{title}{}", mark())), text::LABEL).uppercase().number_of_lines(1).text_color(color::foreground))
                    .child(view().absolute().left(space::S0).right(space::S0).bottom(space::S0).h(stroke::BORDER).bg(color::accent).origin_left().bind_transform(TransformKind::ScaleX, &bar))
            }))
    });
    let body = dynamic(move || {
        view().children(order.get().into_iter().map(move |r| {
            let on = move || picked.get() == Some(r);
            view()
                .flex_row()
                .border_b(stroke::HAIRLINE)
                .border_color(color::border)
                .child(
                    state_transition(nsh_base::button())
                        .accessibility_label(move || props.rows.with(|rows| rows.get(r).cloned()))
                        .on_press(move || {
                            picked.set(Some(r));
                            cx.emit(PivotTableEvent::Select(r as u32));
                        })
                        .flex_1()
                        .min_w(move || name_w.get())
                        .min_h(touch_height(size::CONTROL))
                        .justify_center()
                        .px(space::S2)
                        .bg(move || if on() { color::foreground() } else { color::card() })
                        .hover(|s| s.bg(color::muted))
                        .child(typeset(text(move || props.rows.with(|rows| rows.get(r).cloned().unwrap_or_default())), text::LABEL).uppercase().number_of_lines(1).text_color(move || if on() { color::background() } else { color::foreground() })),
                )
                .children((0..=width()).map(move |c| {
                    let total = c == width();
                    let v = move || if total { row_sum(r) } else { value(r, c) };
                    let share = move || if heat() && !total && peak.get() > 0.0 { (v() / peak.get()) as f32 * 0.4 } else { 0.0 };
                    view()
                        .relative()
                        .w(move || cell_w.get())
                        .justify_center()
                        .items_end()
                        .px(space::S2)
                        .border_l(stroke::HAIRLINE)
                        .border_color(color::border)
                        .bg(move || if total { color::muted() } else { color::card() })
                        .child(view().absolute().inset(space::S0).bg(color::accent).opacity(share))
                        .child(typeset(text(move || figure(v())), if total { text::LABEL } else { text::BODY }).number_of_lines(1).text_color(color::foreground))
                }))
        }))
    });
    let foot = dynamic(move || {
        view()
            .flex_row()
            .bg(color::foreground)
            .child(typeset(text(props.total), text::LABEL).flex_1().min_w(move || name_w.get()).p(space::S2).uppercase().text_color(color::background))
            .children((0..=width()).map(move |c| {
                let v = move || if c == width() { (0..width()).map(column_sum).sum() } else { column_sum(c) };
                typeset(text(move || figure(v())), text::LABEL).w(move || cell_w.get()).p(space::S2).text_right().number_of_lines(1).text_color(color::background)
            }))
    });
    scroll()
        .horizontal()
        .w_full()
        .child(
            view()
                .accessible(true)
                .role(AccessibilityRole::Table)
                .label(props.label)
                .rounded(radius::MICRO)
                .border(stroke::BORDER)
                .border_color(color::foreground)
                .bg(color::card)
                .overflow_hidden()
                .child(head)
                .child(body)
                .child(foot),
        )
}
