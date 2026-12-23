//! 0143 EditableTable: parameter rows whose value cells edit in place; a number cell keeps a number (reference image 7 ORDERBOOKLADDER, image 3 Edit Selected Token).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    InlineEditVariant, inline_edit,
    motion::animate,
    styled::{
        text::{measure, typeset},
        text_field::shake,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of an [`EditableTable`]; `grid` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum EditableTableVariant {
    /// Ruled rows in a 2 pt frame.
    #[default]
    Grid,
    /// An ink header band over open rows.
    Sheet,
}

/// The props of [`EditableTable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EditableTableProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The column titles; the first column names the row and does not edit.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// The rows, one text per column; the table keeps edits until the app sets other rows.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// What screen readers hear on a cell; `{cell}` is the row name and the column title.
    #[prop(default)]
    pub edit: Prop<SharedString>,
    /// Shown when a number cell gets text that is not a number.
    #[prop(default)]
    pub invalid: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<EditableTableVariant>,
}

/// What an [`EditableTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EditableTableEvent {
    /// A cell kept an edit: its row, its column and the new text.
    #[args(row, column, value)]
    Change(u32, u32, String),
}

/// Whether `cell` reads as a number.
fn numeric(cell: &str) -> bool {
    cell.trim().parse::<f64>().is_ok()
}

/// A table of InlineEdit cells: a kept edit flashes its cell vermilion, a number cell refuses text with a shake and the note.
#[component]
pub fn EditableTable(props: EditableTableProps, cx: Scope<EditableTableEvent>) -> impl IntoElement {
    let cells = signal(props.rows.get_untracked());
    effect(move || cells.set(props.rows.get()));
    let refused = signal(None::<(usize, usize)>);
    let revision = signal(0_u32);
    let kept = signal(None::<(usize, usize)>);
    let glow = animated_value(0.0);
    let offset = animated_value(0.0);
    let sheet = move || props.variant.get() == EditableTableVariant::Sheet;
    let cell = move |r: usize, c: usize| cells.with(|rows| rows.get(r).and_then(|row| row.get(c)).cloned().unwrap_or_default());
    let commit = move |r: usize, c: usize, value: &str| {
        let value = value.trim().to_string();
        if numeric(&cell(r, c)) && !numeric(&value) {
            refused.set(Some((r, c)));
            revision.update(|n| *n += 1);
            shake(&offset);
            log::warn!("editable table: row {r} column {c} refused {value:?}, not a number");
            return;
        }
        refused.set(None);
        cells.update(|rows| rows[r][c] = SharedString::from(value.clone()));
        kept.set(Some((r, c)));
        glow.set(1.0);
        animate(&glow, 0.0, motion::EMPHASIS, motion::OUT);
        cx.emit(EditableTableEvent::Change(r as u32, c as u32, value));
    };
    let need = computed(move || {
        props.rows.with(|rows| {
            props.columns.with(|titles| {
                (0..titles.len())
                    .map(|c| {
                        let body = rows.iter().filter_map(|row| row.get(c)).map(|v| if c == 0 { measure(v, text::LABEL) } else { (measure(v, text::INPUT) + space::S1.0 * 2.0 + space::S2.0 + space::S4.0).max(space::S9.0) });
                        (body.fold(measure(&titles[c], text::LABEL), f32::max) + space::S3.0 * 2.0 + stroke::HAIRLINE.0).ceil()
                    })
                    .collect::<Vec<f32>>()
            })
        })
    });
    let least = move |c: usize| px(need.with(|n| n.get(c).copied().unwrap_or(0.0)));
    let viewport = signal(0.0_f32);
    let width = move || px(viewport.get().max(need.with(|n| n.iter().sum::<f32>())));
    let head = dynamic(move || {
        view()
            .flex_row()
            .h(size::CONTROL)
            .bg(move || if sheet() { color::foreground() } else { color::muted() })
            .border_b(stroke::BORDER)
            .border_color(color::foreground)
            .children(props.columns.with(|columns| {
                columns
                    .iter()
                    .enumerate()
                    .map(|(c, title)| {
                        typeset(text(title.clone()), text::LABEL)
                            .flex_1()
                            .basis(space::S0)
                            .min_w(move || least(c))
                            .px(space::S3)
                            .py(space::S2)
                            .uppercase()
                            .number_of_lines(1)
                            .map(|t| if c == 0 { t.text_left() } else { t.text_right() })
                            .text_color(move || if sheet() { color::background() } else { color::muted_foreground() })
                    })
                    .collect::<Vec<_>>()
            }))
    });
    let body = dynamic(move || {
        let count = props.rows.with(Vec::len);
        let width = props.columns.with(Vec::len);
        view().children((0..count).map(move |r| {
            view()
                .flex_row()
                .items_center()
                .min_h(size::TOUCH_MIN)
                .border_b(stroke::HAIRLINE)
                .border_color(color::border)
                .bg(move || if !sheet() && r % 2 == 1 { color::muted() } else { color::card() })
                .children((0..width).map(move |c| {
                    let hot = move || kept.get() == Some((r, c));
                    view()
                        .relative()
                        .flex_1()
                        .basis(space::S0)
                        .min_w(move || least(c))
                        .h_full()
                        .justify_center()
                        .px(space::S3)
                        .border_l(if c == 0 { space::S0 } else { stroke::HAIRLINE })
                        .border_color(color::border)
                        .map(|v| if c == 0 { v.items_start() } else { v.items_end() })
                        .child(view().absolute().inset(space::S0).bg(color::accent).bind_opacity(&glow).style_when(move || !hot(), |s| s.hidden()))
                        .child(if c == 0 {
                            typeset(text(move || cell(r, 0)), text::LABEL).uppercase().number_of_lines(1).text_color(color::foreground).into_element()
                        } else {
                            dynamic(move || {
                                revision.get();
                                let name = props.edit.with(|e| e.replace("{cell}", &format!("{} {}", cell(r, 0), props.columns.with(|t| t.get(c).cloned().unwrap_or_default()))));
                                inline_edit()
                                    .value(move || cell(r, c))
                                    .label(name)
                                    .variant(InlineEditVariant::Body)
                                    .on_commit(move |v: &String| commit(r, c, v))
                            })
                            .into_element()
                        })
                }))
        }))
    });
    view()
        .w_full()
        .gap(space::S2)
        .child(
            view()
                .accessible(true)
                .role(AccessibilityRole::Table)
                .label(props.label)
                .rounded(radius::MICRO)
                .border(move || if sheet() { space::S0 } else { stroke::BORDER })
                .border_color(color::foreground)
                .bg(color::card)
                .overflow_hidden()
                .bind_transform(TransformKind::TranslateX, &offset)
                .child(scroll().horizontal().on_layout(move |frame: &Bounds<Points>| viewport.set(frame.size.width.0)).child(view().w(width).child(head).child(body))),
        )
        .child(dynamic(move || refused.get().is_some().then(|| typeset(text(props.invalid), text::BODY).text_color(color::destructive))))
}
