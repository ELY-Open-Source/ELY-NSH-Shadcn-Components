//! 0143 EditableTable: rows whose cells edit in place, where a number stays a number.

use nsh_base::Input;
use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        data_table::{PAD, cell_type, figure, figures, frame},
        icon::{IconGlyph, icon},
        look::{named, raised, ringed, says, wrong},
        stat_card::spoken,
        text::{measure, typeset},
        text_field::{entry, shake},
    },
    tokens::{color, motion, opacity, radius, size, space, stroke, text},
};

/// The look of an [`EditableTable`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum EditableTableVariant {
    /// Rows on hairlines in a frame.
    #[default]
    Default,
    /// The rows alone, for a table inside a card.
    Plain,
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
    /// What screen readers hear on a cell; `{cell}` is the row's name and the column title, heard alone without it.
    #[prop(default)]
    pub edit: Prop<SharedString>,
    /// The line under the table after a number cell was given text that is no number.
    #[prop(default)]
    pub invalid: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<EditableTableVariant>,
}

/// What an [`EditableTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EditableTableEvent {
    /// A cell kept a new text: its row, its column and the text.
    #[args(row, column, value)]
    Change(u32, u32, String),
}

/// The narrowest a field gets.
const FIELD: f32 = space::S16.0;

/// Text that edits in place, its input finished by `look`: Return or leaving it hands a new text to `keep`, which says whether it takes it, and Escape puts the old one back.
pub(crate) fn cell_field(
    value: impl Fn() -> SharedString + Copy + 'static,
    label: impl Fn() -> SharedString + 'static,
    keep: impl Fn(String) -> bool + Copy + 'static,
    look: impl FnOnce(Input) -> Input,
) -> View {
    let draft = signal(untracked(value).to_string());
    let reset = move || draft.set(untracked(value).to_string());
    effect(move || draft.set(value().to_string()));
    let (nudge, glow) = (animated_value(0.0), animated_value(0.0));
    let (me, editing) = (element_ref(), signal(false));
    let leave = move || {
        let next = draft.get_untracked().trim().to_string();
        if next != untracked(value).as_ref() {
            if keep(next) {
                glow.set(1.0);
                animate(&glow, 0.0, motion::EMPHASIS, motion::OUT);
            } else {
                shake(&nudge);
            }
        }
        reset();
    };
    effect(move || {
        if editing.get() {
            on_key_with("escape", KeyOptions { when: When::Always, ..KeyOptions::default() }, move |_| {
                reset();
                me.blur();
            });
        }
    });
    let field = nsh_base::input()
        .element_ref(&me)
        .value(draft)
        .label(label)
        .on_focus(move || editing.set(true))
        .on_change(move |text: &str| draft.set(text.to_string()))
        .on_submit(move |_: &str| {
            leave();
            me.blur();
        })
        .on_blur(move || {
            editing.set(false);
            leave();
        });
    // Without a pointer to show where text edits, its box always shows.
    let edge = move || if is_desktop() { AdaptiveColor::TRANSPARENT } else { color::input() };
    state_transition(view())
        .relative()
        .min_w(px(FIELD))
        .h(touch_height(size::CONTROL_SMALL))
        .rounded(radius::MD)
        .border(stroke::BORDER)
        .border_color(edge)
        .hover(|s| s.bg(color::accent))
        .focus_within(|s| ringed(s).bg(raised))
        .bind_transform(TransformKind::TranslateX, &nudge)
        .child(view().absolute().inset(space::S0).rounded(radius::MD).bg(|| color::primary().opacity(opacity::TINT)).bind_opacity(&glow))
        .child(look(entry(field, Prop::from(Size::Small), Prop::from(false), Prop::from(false)).px(space::S2).tabular_nums()))
}

/// A table of fields: a kept text glows once, one refused shakes, goes back and is told why until the next edit.
#[component]
pub fn EditableTable(props: EditableTableProps, cx: Scope<EditableTableEvent>) -> impl IntoElement {
    let cells = signal(props.rows.get_untracked());
    let refused = signal(None::<(usize, usize)>);
    effect(move || {
        cells.set(props.rows.get());
        refused.set(None);
    });
    let count = computed(move || (cells.with(Vec::len), props.columns.with(Vec::len)));
    let cell = move |r: usize, c: usize| cells.with(|rows| rows.get(r).and_then(|row| row.get(c)).cloned().unwrap_or_default());
    let title = move |c: usize| props.columns.with(|t| t.get(c).cloned().unwrap_or_default());
    // Each column's least width, and whether it is of numbers.
    let needs = computed(move || {
        let of = |(c, title): (usize, &SharedString)| {
            cells.with(|rows| {
                let texts = || rows.iter().filter_map(|row| row.get(c)).map(|s| s.as_ref());
                let least = if c == 0 { 0.0 } else { FIELD };
                let widest = texts().map(|t| measure(t, cell_type(c))).fold(least.max(measure(title, text::LABEL)), f32::max);
                ((widest + PAD.0 * 2.0).ceil(), figures(texts()))
            })
        };
        props.columns.with(|titles| titles.iter().enumerate().map(of).collect::<Vec<_>>())
    });
    let width = move |c: usize| px(needs.with(|n| n.get(c).map_or(0.0, |n| n.0)));
    let right = move |c: usize| needs.with(|n| n.get(c).is_some_and(|n| n.1));
    let keep = move |r: usize, c: usize, value: String| {
        if figure(&cell(r, c)).is_some() && figure(&value).is_none() {
            log::warn!("editable table: row {r} column {c} refused {value:?}, not a number");
            refused.set(Some((r, c)));
            return false;
        }
        refused.set(None);
        cells.update(|rows| {
            if let Some(row) = rows.get_mut(r) {
                row.resize(row.len().max(c + 1), SharedString::default());
                row[c] = SharedString::from(value.clone());
            }
        });
        cx.emit(EditableTableEvent::Change(r as u32, c as u32, value));
        true
    };
    let head = dynamic(move || {
        let titles = (0..count.get().1).map(|c| {
            if !says(&title(c)) {
                return view().flex_grow(1.0).basis(move || width(c)).into_element();
            }
            typeset(text(move || title(c)).number_of_lines(1), text::LABEL).flex_grow(1.0).basis(move || width(c)).px(PAD).style_when(move || right(c), |s| s.text_right()).into_element()
        });
        view()
            .flex_row()
            .items_center()
            .h(size::CONTROL_LARGE)
            .px(space::S1)
            .border_b(if count.get().0 == 0 { space::S0 } else { stroke::BORDER })
            .border_color(color::border)
            .children(titles.collect::<Vec<_>>())
    });
    let row = move |r: usize| {
        let field = move |c: usize| {
            let name = move || {
                let of = Some(spoken([cell(r, 0), title(c)])).filter(|of| says(of)).unwrap_or_else(|| props.label.get().to_string());
                SharedString::from(props.edit.with(|e| if !says(e) { of.clone() } else { e.replace("{cell}", &of) }))
            };
            // The field reaches past its text, which stands under the title.
            view().flex_grow(1.0).basis(move || width(c)).px(PAD - space::S2 - stroke::BORDER).child(
                cell_field(move || cell(r, c), name, move |value| keep(r, c, value), move |i| i.select_text_on_focus(true).style_when(move || right(c), |s| s.text_right())).style_when(move || refused.get() == Some((r, c)), wrong),
            )
        };
        let name = view().flex_grow(1.0).basis(move || width(0)).px(PAD).child(named(move || cell(r, 0), move || typeset(text(move || cell(r, 0)).number_of_lines(1), cell_type(0))));
        view()
            .flex_row()
            .items_center()
            .h(touch_height(size::CONTROL_SMALL) + space::S1 * 2.0)
            .px(space::S1)
            .border_b(move || if r + 1 == count.get().0 { space::S0 } else { stroke::BORDER })
            .border_color(color::border)
            .child(name)
            .children((1..count.get_untracked().1).map(field))
    };
    let body = dynamic(move || (0..count.get().0).map(row).collect::<Vec<_>>());
    let viewport = signal(0.0_f32);
    let whole = move || px(viewport.get().max(needs.with(|n| n.iter().map(|n| n.0).sum::<f32>()) + space::S1.0 * 2.0));
    let table = move || scroll().horizontal().on_layout(move |b: &Bounds<Points>| viewport.set(b.size.width.0)).child(view().w(whole).child(head).child(body));
    let framed = move || props.variant.get() == EditableTableVariant::Default;
    view()
        .w_full()
        .gap(space::S2)
        .child(
            frame(view())
                .role(AccessibilityRole::Table)
                .label(props.label)
                .style_when(move || !framed(), |s| s.border(space::S0).rounded(radius::NONE).bg(|| AdaptiveColor::TRANSPARENT))
                .child(table()),
        )
        .child(dynamic(move || {
            (refused.get().is_some() && props.invalid.with(|i| says(i))).then(|| {
                view()
                    .role(AccessibilityRole::Alert)
                    .flex_row()
                    .items_center()
                    .gap(space::S1_5)
                    .text_color(color::destructive)
                    .child(icon().glyph(IconGlyph::Alert).size(Size::Small))
                    .child(typeset(text(props.invalid), text::BODY).flex_shrink(1.0))
            })
        }))
}
