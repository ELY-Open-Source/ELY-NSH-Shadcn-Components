//! 0159 DiffViewer: two versions of a text compared line by line, split or unified (reference image 7 ORDERBOOKLADDER bid and ask sides).

use nsh_core::prelude::*;

use crate::{
    Size, segmented_control,
    styled::text::{measure, typeset},
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`DiffViewer`] at first; `split` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DiffViewerVariant {
    /// Before and after side by side, kept lines level.
    #[default]
    Split,
    /// One column, removed lines over the added ones.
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
    /// The layout at first.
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

/// The lines of `a` and `b` matched by their longest common run.
fn compare(a: &[SharedString], b: &[SharedString]) -> Vec<Line> {
    let mut run = vec![vec![0_u32; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            run[i][j] = if a[i] == b[j] { run[i + 1][j + 1] + 1 } else { run[i + 1][j].max(run[i][j + 1]) };
        }
    }
    let (mut i, mut j, mut out) = (0, 0, Vec::new());
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i] == b[j] {
            out.push(Line::Kept(i, j));
            (i, j) = (i + 1, j + 1);
        } else if j < b.len() && (i == a.len() || run[i][j + 1] >= run[i + 1][j]) {
            out.push(Line::Added(j));
            j += 1;
        } else {
            out.push(Line::Removed(i));
            i += 1;
        }
    }
    out
}

/// A diff: removed lines strike through on a muted band, added ones carry a vermilion edge; the switch flips the layout in place.
#[component]
pub fn DiffViewer(props: DiffViewerProps) -> impl IntoElement {
    let unified = signal(props.variant.get_untracked() == DiffViewerVariant::Unified);
    effect(move || unified.set(props.variant.get() == DiffViewerVariant::Unified));
    let lines = computed(move || props.before.with(|a| props.after.with(|b| compare(a, b))));
    let tally = move |which: usize, n: usize| props.counts.with(|c| c.get(which).map(|t| t.replace("{n}", &n.to_string())).unwrap_or_default());
    let added = move || lines.with(|l| l.iter().filter(|x| matches!(x, Line::Added(_))).count());
    let removed = move || lines.with(|l| l.iter().filter(|x| matches!(x, Line::Removed(_))).count());
    let side_w = computed(move || {
        let max_line = |lines: &[SharedString]| lines.iter().map(|s| measure(s, text::BODY)).fold(0.0_f32, f32::max);
        let code = props.before.with(|a| max_line(a)).max(props.after.with(|b| max_line(b))) + stroke::BORDER.0 + space::S5.0 + space::S2.0 * 2.0;
        let head = props.titles.with(|t| t.iter().map(|s| measure(s, text::MICRO)).fold(0.0_f32, f32::max)) + space::S2.0 * 2.0;
        code.max(head).ceil()
    });
    let text_of = move |side: bool, i: usize| if side { props.after.with(|t| t.get(i).cloned().unwrap_or_default()) } else { props.before.with(|t| t.get(i).cloned().unwrap_or_default()) };
    let row = move |sign: &'static str, body: SharedString, kind: Option<bool>| {
        view()
            .accessible(true)
            .label(format!("{sign} {body}"))
            .flex_1()
            .basis(space::S0)
            .min_w(space::S0)
            .flex_row()
            .min_h(size::CONTROL_SMALL)
            .border_l(stroke::BORDER)
            .border_color(match kind {
                Some(true) => color::accent(),
                Some(false) => color::muted_foreground(),
                None => AdaptiveColor::TRANSPARENT,
            })
            .bg(if kind == Some(false) { color::muted() } else { color::card() })
            .child(typeset(text(sign), text::BODY).w(space::S5).flex_shrink(0.0).text_center().text_color(color::muted_foreground))
            .child(
                typeset(text(body), text::BODY)
                    .flex_1()
                    .pr(space::S2)
                    .text_color(if kind == Some(false) { color::muted_foreground() } else { color::foreground() })
                    .map(|t| if kind == Some(false) { t.line_through() } else { t }),
            )
    };
    let blank = move || view().flex_1().basis(space::S0).min_h(size::CONTROL_SMALL).bg(color::muted).border_l(stroke::BORDER).border_color(color::border);
    let body = dynamic(move || {
        let split = !unified.get();
        let all = lines.get();
        let ordered: Vec<Line> = if split {
            all
        } else {
            let mut out = Vec::new();
            let mut held: Vec<Line> = Vec::new();
            for l in all {
                match l {
                    Line::Added(_) => held.push(l),
                    Line::Removed(_) => out.push(l),
                    Line::Kept(..) => {
                        out.append(&mut held);
                        out.push(l);
                    }
                }
            }
            out.append(&mut held);
            out
        };
        view().children(ordered.into_iter().map(move |l| {
            let line = view().flex_row().gap(stroke::HAIRLINE).border_b(stroke::HAIRLINE).border_color(color::border);
            match (l, split) {
                (Line::Kept(i, j), true) => line.child(row(" ", text_of(false, i), None)).child(row(" ", text_of(true, j), None)),
                (Line::Kept(i, _), false) => line.child(row(" ", text_of(false, i), None)),
                (Line::Removed(i), true) => line.child(row("−", text_of(false, i), Some(false))).child(blank()),
                (Line::Added(j), true) => line.child(blank()).child(row("+", text_of(true, j), Some(true))),
                (Line::Removed(i), false) => line.child(row("−", text_of(false, i), Some(false))),
                (Line::Added(j), false) => line.child(row("+", text_of(true, j), Some(true))),
            }
        }))
    });
    let title = move |at: usize| props.titles.with(|t| t.get(at).cloned().unwrap_or_default());
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .overflow_hidden()
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(space::S2)
                .p(space::S2)
                .border_b(stroke::BORDER)
                .border_color(color::foreground)
                .child(
                    view()
                        .flex_row()
                        .gap(space::S2)
                        .child(typeset(text(move || tally(0, added())), text::MICRO).uppercase().px(space::S1).bg(color::accent).text_color(color::accent_foreground))
                        .child(typeset(text(move || tally(1, removed())), text::MICRO).uppercase().px(space::S1).bg(color::muted).text_color(color::foreground)),
                )
                .child(
                    segmented_control()
                        .label(props.label)
                        .items(props.modes)
                        .value(move || u32::from(unified.get()))
                        .size(Size::Small)
                        .on_change(move |i: &u32| unified.set(*i == 1)),
                ),
        )
        .child(
            scroll().horizontal().w_full().child(
                view()
                    .w_full()
                    .min_w(move || px(if unified.get() { side_w.get() } else { side_w.get() * 2.0 + stroke::HAIRLINE.0 }))
                    .child(
                        view()
                            .flex_row()
                            .gap(stroke::HAIRLINE)
                            .bg(color::muted)
                            .border_b(stroke::HAIRLINE)
                            .border_color(color::border)
                            .child(typeset(text(move || if unified.get() { format!("{} → {}", title(0), title(1)) } else { title(0).to_string() }), text::MICRO).flex_1().p(space::S2).uppercase().text_color(color::foreground))
                            .child(typeset(text(move || title(1)), text::MICRO).flex_1().p(space::S2).uppercase().text_color(color::foreground).style_when(move || unified.get(), |s| s.hidden())),
                    )
                    .child(body),
            ),
        )
}
