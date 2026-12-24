//! 0159 DiffViewer: two versions of a text compared line by line, side by side or in one column, signs and numbers in the gutter.

use nsh_core::prelude::*;

use crate::{
    SegmentedControlElement, Size, segmented_control,
    styled::{
        data_table::frame,
        look::says,
        text::{measure, typeset},
    },
    tokens::{color, opacity, space, stroke, text},
};

/// The layout of a [`DiffViewer`] at first; `split` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DiffViewerVariant {
    /// Before and after side by side, a changed line beside the one that took its place.
    #[default]
    Split,
    /// One column, the removed lines over the added ones.
    Unified,
}

/// The props of [`DiffViewer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DiffViewerProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The titles of the before and after sides.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// The lines before.
    #[prop(default)]
    pub before: Prop<Vec<SharedString>>,
    /// The lines after.
    #[prop(default)]
    pub after: Prop<Vec<SharedString>>,
    /// The tallies of added and removed lines; `{n}` is the count.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// The names of the split and unified layouts, on the switch between them.
    #[prop(default)]
    pub modes: Prop<Vec<SharedString>>,
    /// The layout at first; the switch changes it.
    #[prop(default)]
    pub variant: Prop<DiffViewerVariant>,
}

/// A line of the comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Line {
    /// In both: its index before and after.
    Kept(usize, usize),
    /// Only before.
    Removed(usize),
    /// Only after.
    Added(usize),
}

/// What a row shows: a line, or nothing where the other side has one more.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Row {
    /// One line across, or a kept line on both sides.
    One(Line),
    /// The removed line and the added one side by side.
    Two(Option<usize>, Option<usize>),
}

/// The lines of `a` and `b` matched by their longest common run, the removed ones of a change before the added ones.
fn compare(a: &[SharedString], b: &[SharedString]) -> Vec<Line> {
    let head = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let tail = a[head..].iter().rev().zip(b[head..].iter().rev()).take_while(|(x, y)| x == y).count();
    // Only what lies between the lines both begin and end with is searched.
    let (n, m) = (a.len() - head - tail, b.len() - head - tail);
    let same = |i: usize, j: usize| a[head + i] == b[head + j];
    let mut run = vec![vec![0_u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            run[i][j] = if same(i, j) { run[i + 1][j + 1] + 1 } else { run[i + 1][j].max(run[i][j + 1]) };
        }
    }
    let mut lines: Vec<Line> = (0..head).map(|i| Line::Kept(i, i)).collect();
    let (mut i, mut j, mut added) = (0, 0, Vec::new());
    while i < n || j < m {
        if i < n && j < m && same(i, j) {
            lines.append(&mut added);
            lines.push(Line::Kept(head + i, head + j));
            (i, j) = (i + 1, j + 1);
        } else if j < m && (i == n || run[i][j + 1] > run[i + 1][j]) {
            added.push(Line::Added(head + j));
            j += 1;
        } else {
            lines.push(Line::Removed(head + i));
            i += 1;
        }
    }
    lines.append(&mut added);
    lines.extend((0..tail).map(|t| Line::Kept(head + n + t, head + m + t)));
    lines
}

/// The rows of `lines` side by side: each change's removed lines beside its added ones.
fn paired(lines: &[Line]) -> Vec<Row> {
    let mut rows = Vec::new();
    let (mut removed, mut added) = (Vec::new(), Vec::new());
    let flush = |removed: &mut Vec<usize>, added: &mut Vec<usize>, rows: &mut Vec<Row>| {
        rows.extend((0..removed.len().max(added.len())).map(|k| Row::Two(removed.get(k).copied(), added.get(k).copied())));
        removed.clear();
        added.clear();
    };
    for line in lines {
        match *line {
            Line::Removed(i) => removed.push(i),
            Line::Added(j) => added.push(j),
            Line::Kept(..) => {
                flush(&mut removed, &mut added, &mut rows);
                rows.push(Row::One(*line));
            }
        }
    }
    flush(&mut removed, &mut added, &mut rows);
    rows
}

/// A segmented control for a toolbar, where its own caption has no place: the box clips it.
pub(crate) fn uncaptioned(control: SegmentedControlElement) -> View {
    view().flex_shrink(1.0).overflow_hidden().child(control.mt(-(text::LABEL.line_height + space::S2)))
}

/// A side of a row: the line's number, its sign and its text on a tint of its kind; screen readers hear the sign and the text.
fn side(number: usize, sign: &'static str, body: SharedString, digits: f32) -> View {
    let tone = move || match sign {
        "+" => Some(color::success()),
        "−" => Some(color::destructive()),
        _ => None,
    };
    let code = |words: SharedString| typeset(text(words), text::CODE);
    view()
        .accessible(true)
        .label(format!("{sign} {body}").trim_start().to_string())
        .flex_1()
        .basis(space::S0)
        .flex_row()
        .bg(move || tone().map_or(AdaptiveColor::TRANSPARENT, |c| c.opacity(opacity::TINT)))
        .child(code((number + 1).to_string().into()).w(px(digits)).ml(space::S3).flex_shrink(0.0).text_right().text_color(color::muted_foreground))
        .child(code(sign.into()).w(space::S6).flex_shrink(0.0).text_center().text_color(move || tone().unwrap_or_else(color::muted_foreground)))
        .child(code(body).whitespace_nowrap().pr(space::S3).text_color(color::card_foreground))
}

/// A diff whose switch lays the same lines out again; lines too long for the width given scroll sideways.
#[component]
pub fn DiffViewer(props: DiffViewerProps) -> impl IntoElement {
    let unified = signal(false);
    effect(move || unified.set(props.variant.get() == DiffViewerVariant::Unified));
    let lines = computed(move || props.before.with(|a| props.after.with(|b| compare(a, b))));
    let rows = computed(move || lines.with(|l| if unified.get() { l.iter().copied().map(Row::One).collect() } else { paired(l) }));
    let tally = move |which: usize, of: fn(&Line) -> bool| {
        let n = lines.with(|l| l.iter().filter(|line| of(line)).count());
        props.counts.with(|c| c.get(which).map(|t| t.replace("{n}", &n.to_string())).unwrap_or_default())
    };
    let title = move |at: usize| props.titles.with(|t| t.get(at).cloned().unwrap_or_default());
    let before = move |i: usize| props.before.with(|t| t.get(i).cloned().unwrap_or_default());
    let after = move |j: usize| props.after.with(|t| t.get(j).cloned().unwrap_or_default());
    // The width of the line numbers, and the least width of a side.
    let digits = computed(move || measure(&props.before.with(Vec::len).max(props.after.with(Vec::len)).max(1).to_string(), text::CODE).ceil() + stroke::BORDER.0);
    let least = computed(move || {
        let longest = |lines: &[SharedString]| lines.iter().map(|s| measure(s, text::CODE)).fold(0.0_f32, f32::max);
        (props.before.with(|a| longest(a)).max(props.after.with(|b| longest(b))) + digits.get() + space::S3.0 * 2.0 + space::S6.0).ceil()
    });
    let blank = || view().flex_1().basis(space::S0).bg(color::muted);
    let rule = || view().w(stroke::BORDER).bg(color::border);
    let row = move |row: Row| {
        let wide = digits.get();
        let line = match row {
            Row::One(Line::Kept(i, j)) if !unified.get() => vec![side(i, " ", before(i), wide), rule(), side(j, " ", after(j), wide)],
            Row::One(Line::Kept(_, j)) => vec![side(j, " ", after(j), wide)],
            Row::One(Line::Removed(i)) => vec![side(i, "−", before(i), wide)],
            Row::One(Line::Added(j)) => vec![side(j, "+", after(j), wide)],
            Row::Two(i, j) => vec![i.map_or_else(blank, |i| side(i, "−", before(i), wide)), rule(), j.map_or_else(blank, |j| side(j, "+", after(j), wide))],
        };
        view().flex_row().min_h(text::CODE.line_height).children(line)
    };
    let count = |words: SharedString, tone: fn() -> AdaptiveColor| typeset(text(words), text::LABEL).tabular_nums().text_color(tone);
    let counted = move || says(&tally(0, |l| matches!(l, Line::Added(_)))) || says(&tally(1, |l| matches!(l, Line::Removed(_))));
    let moded = move || props.modes.with(|m| m.iter().any(|m| says(m)));
    let header = move || view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(space::S3)
        .px(space::S4)
        .py(space::S2)
        .child(
            view()
                .flex_row()
                .gap(space::S3)
                .child(dynamic(move || Some(tally(0, |l| matches!(l, Line::Added(_)))).filter(|n| says(n)).map(|n| count(n.into(), color::success))))
                .child(dynamic(move || Some(tally(1, |l| matches!(l, Line::Removed(_)))).filter(|n| says(n)).map(|n| count(n.into(), color::destructive)))),
        )
        .child(when(moded, move || uncaptioned(segmented_control().label(move || SharedString::from(props.modes.get().join(" / "))).items(props.modes).value(move || u32::from(unified.get())).size(Size::Small).on_change(move |i: &u32| unified.set(*i == 1)))));
    let name = |words: SharedString| view().flex_1().basis(space::S0).px(space::S4).py(space::S2).children(says(&words).then(|| typeset(text(words).number_of_lines(1), text::CAPTION).text_color(color::muted_foreground)));
    let titles = move || view().flex_row().border_y(stroke::BORDER).border_color(color::border).child(dynamic(move || {
        if unified.get() { vec![name([title(0), title(1)].iter().filter(|t| says(t)).map(|t| t.as_ref()).collect::<Vec<&str>>().join(" → ").into()).into_element()] } else { vec![name(title(0)).into_element(), rule().into_element(), name(title(1)).into_element()] }
    }));
    let body = view()
        .min_w(relative(1.0))
        .w(move || Length::from(px(if unified.get() { least.get() } else { least.get() * 2.0 + stroke::BORDER.0 })))
        .child(when(move || says(&title(0)) || says(&title(1)), titles))
        .child(view().py(space::S2).child(dynamic(move || rows.get().into_iter().map(row).collect::<Vec<_>>())));
    frame(view()).role(AccessibilityRole::Group).label(props.label).w_full().child(when(move || counted() || moded(), header)).child(scroll().horizontal().child(body))
}
