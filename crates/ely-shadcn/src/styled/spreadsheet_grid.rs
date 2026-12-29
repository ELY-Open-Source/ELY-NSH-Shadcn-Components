//! 0267 SpreadsheetGrid: a sheet of cells with formulas, the chosen cell edited in the bar over it and the selection summed under it.

use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
};

use nsh_core::{AccessibilityValue, RevealOptions, ScrollAlignment, TransformKind, element::linked_signal, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::spring,
    styled::{
        formula_input::{FUNCTION, cell_name, evaluate, mean, readout, total as sum_of},
        look::{either, named, ringed, says},
        rich_text_editor::outline,
        text::typeset,
        text_field::{caption, entry},
    },
    tokens::{TypeStyle, color, motion, opacity, radius, size, space, stroke, text},
};

/// The look of a [`SpreadsheetGrid`]; `grid` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SpreadsheetGridVariant {
    /// Lines between rows and columns.
    #[default]
    Grid,
    /// Lines between rows only, every other row shaded.
    Ledger,
}

/// The props of [`SpreadsheetGrid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpreadsheetGridProps {
    /// The heading above the sheet; screen readers name the sheet by it.
    pub label: Prop<SharedString>,
    /// The name of each column, beside its letter.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// The cells, row by row: a number, words, or a formula after `=`, such as `=SUM(B1:B4)`; the sheet keeps its edits until the app sets others.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The chosen cell's row and column, from 0, with two more numbers the far corner of a selection from there; the sheet keeps what is chosen until the app sets another.
    #[prop(default)]
    pub selected: Prop<Vec<u32>>,
    /// The words, in order: the sheet's name, the formula field, a cell with `{name}`, the sum and the mean of the selection; formulas know the last two as their functions.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SpreadsheetGridVariant>,
}

/// What a [`SpreadsheetGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SpreadsheetGridEvent {
    /// A cell was set: its row and column, from 0, and what it holds now.
    #[args(row, column, value)]
    Edit(u32, u32, String),
    /// Another cell was chosen: its row and column, from 0.
    #[args(row, column)]
    Select(u32, u32),
}

/// A row and a column, from 0.
type Place = (usize, usize);

/// What a cell is worth.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Worth {
    Number(f64),
    /// Words, or nothing.
    Words,
    /// A formula that cannot be worked out: it is wrong, or it comes back to itself.
    Broken,
}

/// The cells with what those worked out so far are worth.
struct Sheet<'a> {
    cells: &'a [Vec<String>],
    functions: &'a [SharedString],
    known: RefCell<HashMap<Place, Worth>>,
}

impl Sheet<'_> {
    fn raw(&self, at: Place) -> &str {
        self.cells.get(at.0).and_then(|row| row.get(at.1)).map_or("", String::as_str)
    }

    /// Works out the formulas `at` needs one after another, so that a chain of any length fits the stack.
    fn worth(&self, at: Place) -> Worth {
        let (mut open, mut begun) = (vec![at], HashSet::new());
        while let Some(&here) = open.last() {
            let Some(formula) = self.raw(here).strip_prefix('=').filter(|_| !self.known.borrow().contains_key(&here)) else {
                open.pop();
                continue;
            };
            begun.insert(here);
            let (broken, missing) = (Cell::new(false), RefCell::new(vec![]));
            let value = evaluate(formula, self.functions, &|column, row| match self.settled((row, column)) {
                Some(Worth::Number(n)) => Some(n),
                Some(Worth::Words) => None,
                // One still being worked out comes back to itself.
                None if !begun.contains(&(row, column)) => {
                    missing.borrow_mut().push((row, column));
                    None
                }
                _ => {
                    broken.set(true);
                    None
                }
            });
            if !broken.get() && !missing.borrow().is_empty() {
                open.append(&mut missing.borrow_mut());
                continue;
            }
            self.known.borrow_mut().insert(here, value.filter(|_| !broken.get()).map_or(Worth::Broken, Worth::Number));
            open.pop();
        }
        self.settled(at).unwrap_or(Worth::Broken)
    }

    /// What a cell is worth, unless it is a formula not worked out yet.
    fn settled(&self, at: Place) -> Option<Worth> {
        let raw = self.raw(at);
        if raw.starts_with('=') {
            return self.known.borrow().get(&at).copied();
        }
        Some(raw.trim().parse().ok().filter(|n: &f64| n.is_finite()).map_or(Worth::Words, Worth::Number))
    }
}

/// What a cell shows and what it is worth: a formula's result, else what was typed.
type Shown = (String, Worth);

/// The least width of a column, and the width of the row numbers.
const COLUMN: Points = Points(space::S16.0 + space::S8.0);
const GUTTER: Points = space::S10;

/// The type of a chosen row's or column's name.
const NAMED: TypeStyle = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };

/// The arrow keys choose a cell and Shift spreads the selection, Return edits it in the bar, Delete clears it; Escape in the bar gives up the edit.
#[component]
pub fn SpreadsheetGrid(props: SpreadsheetGridProps, cx: Scope<SpreadsheetGridEvent>) -> impl IntoElement {
    let ledger = move || props.variant.get() == SpreadsheetGridVariant::Ledger;
    let word = move |at: usize| props.labels.with(|l| l.get(at).filter(|w| says(w)).cloned().unwrap_or_default());
    let cells = linked_signal(move || props.rows.with(|rows| rows.iter().map(|r| r.iter().map(|c| c.to_string()).collect::<Vec<_>>()).collect::<Vec<_>>()));
    let height = computed(move || cells.with(Vec::len).max(1));
    let width = computed(move || props.columns.with(Vec::len).max(cells.with(|c| c.iter().map(Vec::len).max().unwrap_or(1))).max(1));
    let worked = computed(move || {
        let functions = [word(3), word(4)];
        cells.with(|cells| {
            let sheet = Sheet { cells, functions: &functions, known: RefCell::default() };
            let shown = |r: usize, c: usize| -> Shown {
                let raw = cells.get(r).and_then(|row| row.get(c)).cloned().unwrap_or_default();
                match sheet.worth((r, c)) {
                    Worth::Number(n) if raw.starts_with('=') => (readout(n), Worth::Number(n)),
                    worth => (raw, worth),
                }
            };
            (0..height.get()).map(|r| (0..width.get()).map(|c| shown(r, c)).collect::<Vec<_>>()).collect::<Vec<_>>()
        })
    });
    let within = move |at: Place| (at.0.min(height.get() - 1), at.1.min(width.get() - 1));
    let corner = move |at: usize| props.selected.with(|s| s.get(at..at + 2).map(|s| (s[0] as usize, s[1] as usize)));
    let first = linked_signal(move || corner(0).unwrap_or_default());
    let last = linked_signal(move || corner(2).or(corner(0)).unwrap_or_default());
    let (anchor, head) = (move || within(first.get()), move || within(last.get()));
    let raw = move |(r, c): Place| cells.with(|all| all.get(r).and_then(|row| row.get(c)).cloned().unwrap_or_default());
    let draft = linked_signal(move || raw(head()));
    let pick = move |at: Place, spread: bool| {
        let at = untracked(|| within(at));
        last.set(at);
        if !spread {
            first.set(at);
        }
        cx.emit(SpreadsheetGridEvent::Select(at.0 as u32, at.1 as u32));
    };
    let set = move |(r, c): Place, value: String| {
        cells.update(|all| {
            all.resize(all.len().max(r + 1), vec![]);
            let columns = all[r].len().max(c + 1);
            all[r].resize(columns, String::new());
            all[r][c] = value.clone();
        });
        cx.emit(SpreadsheetGridEvent::Edit(r as u32, c as u32, value));
    };
    let span = computed(move || {
        let ((r0, c0), (r1, c1)) = (anchor(), head());
        (r0.min(r1), c0.min(c1), r0.max(r1), c0.max(c1))
    });
    let inside = move |r: usize, c: usize| {
        let (r0, c0, r1, c1) = span.get();
        (r0..=r1).contains(&r) && (c0..=c1).contains(&c)
    };
    let totals = computed(move || {
        let (r0, c0, r1, c1) = span.get();
        let numbers: Vec<f64> = worked.with(|rows| rows.iter().take(r1 + 1).skip(r0).flat_map(|row| row.iter().take(c1 + 1).skip(c0)).filter_map(|cell| if let Worth::Number(n) = cell.1 { Some(n) } else { None }).collect());
        (!numbers.is_empty()).then(|| (sum_of(&numbers), mean(&numbers)))
    });
    let (sheet, bar, focused, writing) = (element_ref(), element_ref(), signal(false), signal(false));
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, for_focus: true, ..KeyOptions::default() };
        for (key, dr, dc) in [("up", -1, 0), ("down", 1, 0), ("left", 0, -1), ("right", 0, 1)] {
            let go = move |spread: bool| {
                let (r, c) = untracked(head);
                pick((r.saturating_add_signed(dr), c.saturating_add_signed(dc)), spread);
            };
            on_key_with(key, KeyOptions { repeat: true, ..keys }, move |_| go(false));
            on_key_with(&format!("shift+{key}"), KeyOptions { repeat: true, ..keys }, move |_| go(true));
        }
        on_key_with("enter", keys, move |_| bar.focus());
        for key in ["delete", "backspace"] {
            on_key_with(key, keys, move |_| set(untracked(head), String::new()));
        }
    });
    effect(move || {
        if writing.get() {
            on_key_with("escape", KeyOptions { when: When::Always, for_focus: true, ..KeyOptions::default() }, move |_| {
                draft.set(untracked(|| raw(head())));
                sheet.focus();
            });
        }
    });
    let row_height = touch_height(size::CONTROL_SMALL);
    // Where each column stands, as laid out: the columns share the width the numbers leave.
    let places = signal(Vec::<(f32, f32)>::new());
    let place = move |c: usize| places.with(|p| p.get(c).copied()).unwrap_or((GUTTER.0 + COLUMN.0 * c as f32, COLUMN.0));
    let start = untracked(|| (place(head().1).0, row_height.0 * (head().0 + 1) as f32));
    let (frame_x, frame_y) = (animated_value(start.0), animated_value(start.1));
    effect(move || {
        let (r, c) = head();
        spring(&frame_x, place(c).0, motion::SNAP);
        spring(&frame_y, row_height.0 * (r + 1) as f32, motion::SNAP);
    });
    let line = move |c: usize| if ledger() || c + 1 == width.get() { space::S0 } else { stroke::BORDER };
    let cell = move |r: usize, c: usize| {
        let shown = computed(move || worked.with(|w| w.get(r).and_then(|row| row.get(c)).cloned()).unwrap_or((String::new(), Worth::Words)));
        let here = element_ref();
        effect(move || {
            if focused.get() && head() == (r, c) {
                here.reveal(RevealOptions::default().vertical(ScrollAlignment::Nearest));
            }
        });
        let flash = animated_value(0.0);
        let before = stored(None::<Worth>);
        effect(move || {
            let now = shown.get().1;
            let changed = before.replace(Some(now)).is_some_and(|was| was != now);
            if changed && !reduce_motion() && untracked(|| raw((r, c))).starts_with('=') {
                flash.keyframes([Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::EMPHASIS).easing(motion::OUT));
            }
        });
        let broken = move || shown.with(|s| s.1 == Worth::Broken);
        view()
            .element_ref(&here)
            .relative()
            .flex_1()
            .min_w(COLUMN)
            .h(row_height)
            .px(space::S2)
            .justify_center()
            .border_r(move || line(c))
            .border_b(stroke::BORDER)
            .border_color(color::border)
            .bg(move || if inside(r, c) && (r, c) != head() { color::primary().opacity(opacity::TINT) } else if ledger() && r % 2 == 1 { color::muted() } else { AdaptiveColor::TRANSPARENT })
            .accessible(true)
            .role(AccessibilityRole::Cell)
            .label(move || if word(2).is_empty() { cell_name(c, r).into() } else { SharedString::from(word(2).replace("{name}", &cell_name(c, r))) })
            .accessibility_value(move || AccessibilityValue { text: Some(shown.get().0.into()), ..AccessibilityValue::default() })
            .accessibility_state(move || AccessibilityState { selected: inside(r, c), invalid: broken(), ..AccessibilityState::default() })
            .focusable(false)
            .on_press(move || {
                pick((r, c), false);
                sheet.focus();
            })
            .child(view().absolute().inset(space::S0).bg(|| color::primary().opacity(opacity::ERROR_RING)).pointer_events(PointerEvents::None).bind_opacity(&flash))
            .child(
                typeset(text(move || shown.get().0), text::BODY)
                    .number_of_lines(1)
                    .tabular_nums()
                    .style_when(move || matches!(shown.get().1, Worth::Number(_)), |s| s.text_right())
                    .style_when(broken, |s| s.underline().text_decoration_wavy())
                    .text_color(move || if broken() { color::destructive() } else { color::card_foreground() }),
            )
    };
    let place_name = |words: Text, on: Prop<bool>| typeset(words.number_of_lines(1), NAMED).text_color(move || if on.get() { color::accent_foreground() } else { color::muted_foreground() });
    let column = move |c: usize| {
        let on = Prop::bind(move || (span.get().1..=span.get().3).contains(&c));
        let title = move || props.columns.with(|names| names.get(c).cloned().unwrap_or_default());
        let letter = cell_name(c, 0).trim_end_matches('1').to_string();
        view()
            .flex_1()
            .min_w(COLUMN)
            .flex_row()
            .items_center()
            .gap(space::S2)
            .px(space::S2)
            .border_r(move || line(c))
            .border_color(color::border)
            .bg(move || if on.get() { color::accent() } else { AdaptiveColor::TRANSPARENT })
            .on_layout(move |b: &Bounds<Points>| {
                let now = (b.origin.x.0, b.size.width.0);
                if places.with_untracked(|p| p.get(c) != Some(&now)) {
                    places.update(|p| {
                        p.resize(p.len().max(c + 1), (0.0, 0.0));
                        p[c] = now;
                    });
                }
            })
            .accessible(true)
            .role(AccessibilityRole::ColumnHeader)
            .child(place_name(text(letter), on))
            .child(named(title, move || typeset(text(title).number_of_lines(1), NAMED).flex_shrink(1.0).text_color(color::card_foreground)))
    };
    let gutter = || view().w(GUTTER).flex_shrink_0().items_center().justify_center().border_r(stroke::BORDER).border_color(color::border);
    let top = view().flex_row().h(row_height).border_b(stroke::BORDER).border_color(color::border).child(gutter()).child(dynamic(move || (0..width.get()).map(column).collect::<Vec<_>>()));
    let row = move |r: usize| {
        let on = Prop::bind(move || (span.get().0..=span.get().2).contains(&r));
        let number = gutter().border_b(stroke::BORDER).bg(move || if on.get() { color::accent() } else { AdaptiveColor::TRANSPARENT }).child(place_name(text((r + 1).to_string()), on).tabular_nums());
        view().flex_row().accessible(true).role(AccessibilityRole::Row).child(number).child(dynamic(move || (0..width.get()).map(|c| cell(r, c)).collect::<Vec<_>>()))
    };
    let frame = view()
        .absolute()
        .top(space::S0)
        .left(space::S0)
        .w(move || px(place(head().1).1))
        .h(row_height)
        .border(move || if focused.get() { stroke::LINE } else { stroke::BORDER })
        .border_color(move || if focused.get() { color::primary() } else { color::muted_foreground() })
        .pointer_events(PointerEvents::None)
        .bind_transform(TransformKind::TranslateX, &frame_x)
        .bind_transform(TransformKind::TranslateY, &frame_y);
    let input = nsh_base::input()
        .value(move || draft.get())
        .label(move || either(word(1), || props.label.get()))
        .element_ref(&bar)
        .auto_capitalize(AutoCapitalize::None)
        .auto_correct(false)
        .submit_behavior(SubmitBehavior::BlurAndSubmit)
        .on_focus(move || writing.set(true))
        .on_blur(move || writing.set(false))
        .on_change(move |t: &str| draft.set(t.to_string()))
        .on_submit(move |t: &str| {
            let at = untracked(head);
            set(at, t.to_string());
            pick((at.0 + 1, at.1), false);
            sheet.focus();
        });
    let formula = view()
        .flex_row()
        .items_center()
        .h(touch_height(size::CONTROL_LARGE))
        .border_b(stroke::BORDER)
        .border_color(color::border)
        .child(
            typeset(text(move || cell_name(head().1, head().0)).number_of_lines(1), text::MONO)
                .min_w(space::S12)
                .px(space::S3)
                .text_center(),
        )
        .child(view().w(stroke::BORDER).h(space::S4).mr(space::S3).bg(color::border))
        .child(outline(FUNCTION).text_color(color::muted_foreground))
        .child(entry(input, Prop::from(Size::Default), Prop::from(false), Prop::from(false)).px(space::S2).font_family(|| text::CODE.font).text_size(|| text::CODE.size));
    let total = move |name: usize, of: fn((f64, f64)) -> f64| {
        view()
            .flex_row()
            .flex_shrink(1.0)
            .gap(space::S1)
            .child(named(move || word(name), move || typeset(text(move || word(name)).number_of_lines(1), text::CAPTION).flex_shrink(1.0).text_color(color::muted_foreground)))
            .child(typeset(text(move || totals.get().map(|t| readout(of(t))).unwrap_or_default()), NAMED).tabular_nums())
    };
    let status = move || view()
        .flex_row()
        .items_center()
        .gap(space::S4)
        .h(space::S8)
        .px(space::S3)
        .child(view().flex_grow(1.0).flex_shrink(1.0).child(named(move || word(0), move || typeset(text(move || word(0)).number_of_lines(1), NAMED))))
        .child(when(move || totals.get().is_some(), move || view().flex_row().flex_shrink(1.0).gap(space::S4).child(total(3, |t| t.0)).child(total(4, |t| t.1))));
    view().w_full().gap(space::S2).child(caption(text(props.label).number_of_lines(1))).child(
        view()
            .rounded(radius::LG)
            .border(stroke::BORDER)
            .border_color(color::border)
            .bg(color::card)
            .text_color(color::card_foreground)
            .overflow_hidden()
            .style_when(move || writing.get(), ringed)
            .child(formula)
            .child(
                scroll().horizontal().child(
                    view()
                        .relative()
                        .min_w(relative(1.0))
                        .element_ref(&sheet)
                        .focusable(true)
                        .accessible(true)
                        .role(AccessibilityRole::Grid)
                        .label(props.label)
                        .on_focus(move || focused.set(true))
                        .on_blur(move || focused.set(false))
                        .child(top)
                        .child(dynamic(move || (0..height.get()).map(row).collect::<Vec<_>>()))
                        .child(frame),
                ),
            )
            .child(when(move || !word(0).is_empty() || totals.get().is_some(), status)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn worth(cells: &[&[&str]], at: Place) -> Worth {
        let cells: Vec<Vec<String>> = cells.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect();
        Sheet { cells: &cells, functions: &["SUM".into()], known: RefCell::default() }.worth(at)
    }

    #[test]
    fn a_long_chain_of_formulas_is_worked_out() {
        const LONG: usize = 5000;
        let mut cells: Vec<Vec<String>> = (1..LONG).map(|r| vec![format!("=A{}+1", r + 1)]).collect();
        cells.push(vec!["1".into()]);
        let sheet = Sheet { cells: &cells, functions: &[], known: RefCell::default() };
        assert_eq!(sheet.worth((0, 0)), Worth::Number(LONG as f64));
    }

    #[test]
    fn formulas_share_cells_and_those_that_come_back_are_broken() {
        assert_eq!(worth(&[&["=SUM(B1:B3)", "=B2+B3"], &["", "=B3"], &["", "2"]], (0, 0)), Worth::Number(8.0));
        assert_eq!(worth(&[&["=B1", "=A1"]], (0, 0)), Worth::Broken);
        assert_eq!(worth(&[&["=A1"]], (0, 0)), Worth::Broken);
        assert_eq!(worth(&[&["=SUM(B1:B2)", "=C1"], &["", "3"]], (0, 0)), Worth::Broken);
    }
}
