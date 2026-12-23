//! 0267 SpreadsheetGrid: a sheet of cells with lettered columns, a formula bar and live formulas; the selection frame glides between cells (reference image 7 ORDERBOOKLADDER grid, image 9 db.query console).

use nsh_core::{AccessibilityValue, TransformKind, keymap::When, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        formula_input::{cell_name, evaluate, readout},
        text::typeset,
        text_field::caption,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`SpreadsheetGrid`]; `grid` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SpreadsheetGridVariant {
    /// Every cell ruled.
    #[default]
    Grid,
    /// Rows ruled only, every other row tinted.
    Ledger,
}

/// The props of [`SpreadsheetGrid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpreadsheetGridProps {
    /// What screen readers call the sheet.
    pub label: Prop<SharedString>,
    /// The caption of each column, under its letter.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// The cells, by row: a number, words, or a formula after `=` (`=SUM(B1:B4)`).
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The words: the sheet tab, the formula field, a cell (`{name}`), the sum and the mean of the selection; the formulas know the last two as functions.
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
    /// Another cell was selected: its row and column, from 0.
    #[args(row, column)]
    Select(u32, u32),
}

/// How deep formulas may refer through other formulas; deeper is a cycle.
const DEPTH: u32 = 16;

/// A cell's number: its own, or its formula's; `None` for words, an error or a cycle.
fn number(cells: &[Vec<String>], functions: &[SharedString], row: usize, column: usize, depth: u32) -> Option<f64> {
    let raw = cells.get(row)?.get(column)?;
    match raw.strip_prefix('=') {
        Some(formula) if depth < DEPTH => evaluate(formula, functions, &|c, r| number(cells, functions, r, c, depth + 1)),
        Some(_) => None,
        None => raw.trim().parse().ok(),
    }
}

/// What a cell shows, and whether it is a number.
fn shown(cells: &[Vec<String>], functions: &[SharedString], row: usize, column: usize) -> (String, bool) {
    let raw = cells.get(row).and_then(|r| r.get(column)).cloned().unwrap_or_default();
    match number(cells, functions, row, column, 0) {
        Some(n) if raw.starts_with('=') => (readout(n), true),
        Some(_) => (raw, true),
        None => (raw, false),
    }
}

/// A spreadsheet: arrows move the selection and Shift spreads it, Return edits the cell in the formula bar, Delete clears it; formula results flash when they change and the status line sums the selection.
#[component]
pub fn SpreadsheetGrid(props: SpreadsheetGridProps, cx: Scope<SpreadsheetGridEvent>) -> impl IntoElement {
    let ledger = move || props.variant.get() == SpreadsheetGridVariant::Ledger;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let functions = move || vec![word(3), word(4)];
    let cells = signal(Vec::<Vec<String>>::new());
    effect(move || cells.set(props.rows.with(|rows| rows.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect())));
    let height = move || cells.with(Vec::len).max(1);
    let width = move || props.columns.with(Vec::len).max(cells.with(|c| c.iter().map(Vec::len).max().unwrap_or(1))).max(1);
    let (anchor, head) = (signal((0usize, 0usize)), signal((0usize, 0usize)));
    let draft = signal(String::new());
    let raw = move |(r, c): (usize, usize)| cells.with(|all| all.get(r).and_then(|row| row.get(c)).cloned().unwrap_or_default());
    effect(move || draft.set(raw(head.get())));
    let pick = move |at: (usize, usize), spread: bool| {
        let at = (at.0.min(height() - 1), at.1.min(width() - 1));
        head.set(at);
        if !spread {
            anchor.set(at);
        }
        cx.emit(SpreadsheetGridEvent::Select(at.0 as u32, at.1 as u32));
    };
    let set = move |(r, c): (usize, usize), value: String| {
        cells.update(|all| {
            while all.len() <= r {
                all.push(Vec::new());
            }
            while all[r].len() <= c {
                all[r].push(String::new());
            }
            all[r][c] = value.clone();
        });
        cx.emit(SpreadsheetGridEvent::Edit(r as u32, c as u32, value));
    };
    let span = move || {
        let ((r0, c0), (r1, c1)) = (anchor.get(), head.get());
        (r0.min(r1), c0.min(c1), r0.max(r1), c0.max(c1))
    };
    let inside = move |r: usize, c: usize| {
        let (r0, c0, r1, c1) = span();
        (r0..=r1).contains(&r) && (c0..=c1).contains(&c)
    };
    let totals = computed(move || {
        let (r0, c0, r1, c1) = span();
        let names = functions();
        let values: Vec<f64> = cells.with(|all| (r0..=r1).flat_map(|r| (c0..=c1).map(move |c| (r, c))).filter_map(|(r, c)| number(all, &names, r, c, 0)).collect());
        (!values.is_empty()).then(|| (values.iter().sum::<f64>(), values.iter().sum::<f64>() / values.len() as f64))
    });
    let sheet = element_ref();
    let bar = element_ref();
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        for (key, dr, dc, spread) in [("up", -1, 0, false), ("down", 1, 0, false), ("left", 0, -1, false), ("right", 0, 1, false), ("shift+up", -1, 0, true), ("shift+down", 1, 0, true), ("shift+left", 0, -1, true), ("shift+right", 0, 1, true)] {
            on_key_with(key, KeyOptions { when: When::NotEditing, repeat: true, ..KeyOptions::default() }, move |_| {
                let (r, c) = head.get_untracked();
                pick(((r as i32 + dr).max(0) as usize, (c as i32 + dc).max(0) as usize), spread);
            });
        }
        on_key_with("enter", KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| bar.focus());
        for key in ["delete", "backspace"] {
            on_key_with(key, KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| set(head.get_untracked(), String::new()));
        }
    });
    let column_w = space::S9 + space::S6;
    let gutter_w = space::S7;
    let row_h = move || touch_height(size::CONTROL);
    let (frame_x, frame_y) = (animated_value(0.0), animated_value(0.0));
    effect(move || {
        let (r, c) = head.get();
        animate(&frame_x, gutter_w.0 + c as f32 * column_w.0, motion::FAST, motion::OUT);
        animate(&frame_y, row_h().0 * (r + 1) as f32, motion::FAST, motion::OUT);
    });
    let cell = move |r: usize, c: usize| {
        let view_of = computed(move || cells.with(|all| shown(all, &functions(), r, c)));
        let formula = move || raw((r, c)).starts_with('=');
        let flash = animated_value(0.0);
        let seen = signal(None::<String>);
        effect(move || {
            let now = view_of.get().0;
            if seen.get_untracked().is_some_and(|before| before != now) && formula() && !reduce_motion() {
                flash.keyframes([Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::EMPHASIS).easing(motion::OUT));
            }
            seen.set(Some(now));
        });
        view()
            .relative()
            .w(column_w)
            .h(row_h)
            .px(space::S2)
            .justify_center()
            .border_r(move || if ledger() { space::S0 } else { stroke::HAIRLINE })
            .border_b(stroke::HAIRLINE)
            .border_color(color::border)
            .bg(move || if inside(r, c) { color::muted() } else if ledger() && r % 2 == 1 { color::background() } else { AdaptiveColor::TRANSPARENT })
            .accessible(true)
            .role(AccessibilityRole::Cell)
            .label(move || SharedString::from(word(2).replace("{name}", &cell_name(c, r))))
            .accessibility_value(move || AccessibilityValue { text: Some(view_of.get().0.into()), ..AccessibilityValue::default() })
            .on_press(move || {
                pick((r, c), false);
                sheet.focus();
            })
            .child(view().absolute().inset(space::S0).bg(color::accent).opacity(0.0).pointer_events(PointerEvents::None).bind_opacity(&flash))
            .child(
                typeset(text(move || view_of.get().0), text::BODY)
                    .number_of_lines(1)
                    .style_when(move || view_of.get().1, |s| s.text_right())
                    .text_color(move || if formula() && !view_of.get().1 { color::destructive() } else if formula() { color::primary() } else { color::foreground() }),
            )
    };
    let header = move || {
        view()
            .flex_row()
            .h(row_h)
            .border_b(stroke::BORDER)
            .border_color(color::foreground)
            .child(view().w(gutter_w).h_full().border_r(stroke::BORDER).border_color(color::foreground))
            .child(dynamic(move || {
                view().flex_row().children((0..width()).map(move |c| {
                    view()
                        .w(column_w)
                        .h_full()
                        .px(space::S2)
                        .justify_center()
                        .border_r(stroke::HAIRLINE)
                        .border_color(color::border)
                        .bg(move || if head.get().1 == c { color::muted() } else { AdaptiveColor::TRANSPARENT })
                        .accessible(true)
                        .role(AccessibilityRole::ColumnHeader)
                        .child(typeset(text(cell_name(c, 0).trim_end_matches('1').to_string()), text::MICRO).text_color(move || if head.get().1 == c { color::accent() } else { color::muted_foreground() }))
                        .child(typeset(text(move || props.columns.with(|cols| cols.get(c).cloned().unwrap_or_default())), text::LABEL).number_of_lines(1).text_color(color::foreground))
                }))
            }))
    };
    let body = move || {
        dynamic(move || {
            view().children((0..height()).map(move |r| {
                view()
                    .flex_row()
                    .accessible(true)
                    .role(AccessibilityRole::Row)
                    .child(
                        typeset(text((r + 1).to_string()), text::BODY)
                            .w(gutter_w)
                            .h(row_h)
                            .pr(space::S2)
                            .text_right()
                            .line_height(row_h)
                            .border_r(stroke::BORDER)
                            .border_b(stroke::HAIRLINE)
                            .border_color(move || if head.get().0 == r { color::accent() } else { color::foreground() })
                            .text_color(move || if head.get().0 == r { color::accent() } else { color::muted_foreground() }),
                    )
                    .child(dynamic(move || view().flex_row().children((0..width()).map(move |c| cell(r, c)))))
            }))
        })
    };
    let frame = view()
        .absolute()
        .top(space::S0)
        .left(space::S0)
        .w(column_w)
        .h(row_h)
        .border(stroke::FOCUS)
        .border_color(move || if focused.get() { color::ring() } else { color::foreground() })
        .pointer_events(PointerEvents::None)
        .bind_transform(TransformKind::TranslateX, &frame_x)
        .bind_transform(TransformKind::TranslateY, &frame_y)
        .child(view().absolute().right(-space::S1).bottom(-space::S1).size(space::S2).bg(color::accent));
    let formula_bar = view()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .h(touch_height(size::CONTROL_LARGE))
        .px(space::S2)
        .border(stroke::BORDER)
        .rounded(radius::MICRO)
        .border_color(color::foreground)
        .bg(color::card)
        .focus_within(|s| s.border_color(color::ring))
        .child(typeset(text(move || cell_name(head.get().1, head.get().0)), text::LABEL).w(space::S8).text_color(color::accent))
        .child(view().w(stroke::HAIRLINE).h(space::S5).bg(color::border))
        .child(
            nsh_base::input()
                .value(draft)
                .label(move || word(1))
                .element_ref(&bar)
                .submit_behavior(SubmitBehavior::BlurAndSubmit)
                .on_change(move |t: &str| draft.set(t.to_string()))
                .on_submit(move |t: &str| {
                    let at = head.get_untracked();
                    set(at, t.to_string());
                    pick((at.0 + 1, at.1), false);
                    sheet.focus();
                })
                .on_key_press(move |key: &str| {
                    if key == "Escape" {
                        draft.set(raw(head.get_untracked()));
                        sheet.focus();
                    }
                })
                .flex_1()
                .min_w(space::S0)
                .h_full()
                .font_family(text::INPUT.font)
                .text_size(text::INPUT.size)
                .text_color(color::card_foreground)
                .caret_color(move || nsh_core::prelude::color(color::ring())),
        );
    let status = view()
        .flex_row()
        .items_center()
        .gap(space::S4)
        .child(state_transition(typeset(text(move || word(0)), text::LABEL).px(space::S3).py(space::S1).bg(color::inverse).text_color(color::inverse_foreground)))
        .child(view().flex_1())
        .child(when(
            move || totals.get().is_some(),
            move || {
                view()
                    .flex_row()
                    .gap(space::S4)
                    .child(typeset(text(move || format!("{} {}", word(3), totals.get().map(|t| readout(t.0)).unwrap_or_default())), text::BODY).text_color(color::foreground))
                    .child(typeset(text(move || format!("{} {}", word(4), totals.get().map(|t| readout(t.1)).unwrap_or_default())), text::BODY).text_color(color::muted_foreground))
            },
        ));
    view()
        .w_full()
        .gap(space::S2)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(formula_bar)
        .child(
            scroll().horizontal().child(
                view()
                    .relative()
                    .border(stroke::BORDER)
                    .border_color(color::foreground)
                    .bg(color::card)
                    .element_ref(&sheet)
                    .focusable(true)
                    .accessible(true)
                    .role(AccessibilityRole::Grid)
                    .label(props.label)
                    .on_focus(move || focused.set(true))
                    .on_blur(move || focused.set(false))
                    .child(header())
                    .child(body())
                    .child(frame),
            ),
        )
        .child(status)
}
