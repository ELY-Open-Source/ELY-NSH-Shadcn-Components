//! 0262 FormulaInput: a formula typed on one line, its tokens colored under it as it was read, with the result.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        look::{named, says},
        mention_input::{Suggesting, covered},
        rich_text_editor::outline,
        text::typeset,
        text_field::{caption, entry, field_box, field_height, hint_line, shake},
    },
    tokens::{TypeStyle, color, space, stroke, text},
};

/// The look of a [`FormulaInput`]; `field` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FormulaInputVariant {
    /// The formula as it was read and its result under the field.
    #[default]
    Field,
    /// The result at the end of the field, nothing under it.
    Inline,
}

/// The props of [`FormulaInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormulaInputProps {
    /// The label above the field; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The formula; the field keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Shown while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The six function names, in the order sum, mean, minimum, maximum, root mean square, decibels.
    #[prop(default)]
    pub functions: Prop<Vec<SharedString>>,
    /// What each function does, shown across from its name in the suggestions.
    #[prop(default)]
    pub descriptions: Prop<Vec<SharedString>>,
    /// The words, in order: the error line, and what stands before the result.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FormulaInputVariant>,
}

/// What a [`FormulaInput`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FormulaInputEvent {
    /// The formula changed: the new text.
    Change(String),
    /// Return was pressed on a formula that can be worked out: its result.
    #[args(result)]
    Submit(f64),
}

/// What a token of a formula is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Token {
    Number,
    Name,
    Cell,
    Operator,
    Bracket,
    Separator,
    Unknown,
}

/// `source` cut into tokens.
pub(crate) fn tokens(source: &str) -> Vec<(Token, String)> {
    let chars: Vec<char> = source.chars().collect();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < chars.len() {
        let c = chars[i];
        let start = i;
        let kind = if c.is_whitespace() {
            i += 1;
            continue;
        } else if c.is_ascii_digit() || c == '.' {
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            Token::Number
        } else if c.is_ascii_alphabetic() {
            while i < chars.len() && chars[i].is_ascii_alphabetic() {
                i += 1;
            }
            let letters = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            if i > letters { Token::Cell } else { Token::Name }
        } else {
            i += 1;
            match c {
                '+' | '-' | '*' | '/' => Token::Operator,
                '(' | ')' => Token::Bracket,
                ',' | ':' => Token::Separator,
                _ => Token::Unknown,
            }
        };
        out.push((kind, chars[start..i].iter().collect()));
    }
    out
}

/// The column and row, from 0, of a cell name such as `B3`.
pub(crate) fn cell(name: &str) -> Option<(usize, usize)> {
    let split = name.find(|c: char| c.is_ascii_digit())?;
    let (letters, digits) = name.split_at(split);
    let place = |c: char| c.is_ascii_alphabetic().then(|| c.to_ascii_uppercase() as usize - 'A' as usize + 1);
    let column = letters.chars().try_fold(0_usize, |n, c| n.checked_mul(26)?.checked_add(place(c)?))?;
    let row = digits.parse::<usize>().ok()?;
    (column > 0 && row > 0).then(|| (column - 1, row - 1))
}

/// The name of the cell at `column` and `row`, from 0.
pub(crate) fn cell_name(column: usize, row: usize) -> String {
    let (mut n, mut letters) = (column + 1, Vec::new());
    while n > 0 {
        letters.push((b'A' + ((n - 1) % 26) as u8) as char);
        n = (n - 1) / 26;
    }
    letters.iter().rev().collect::<String>() + &(row + 1).to_string()
}

/// The most cells a range takes in, and how deep brackets and functions go; a formula past either cannot be read.
const CELLS: usize = 10_000;
const DEPTH: usize = 64;

/// A recursive-descent reader of one formula.
struct Parser<'a> {
    tokens: Vec<(Token, String)>,
    at: usize,
    depth: usize,
    functions: &'a [SharedString],
    lookup: &'a dyn Fn(usize, usize) -> Option<f64>,
}

impl Parser<'_> {
    fn peek(&self) -> Option<&str> {
        self.tokens.get(self.at).map(|t| t.1.as_str())
    }

    fn next(&mut self) -> Option<(Token, String)> {
        let token = self.tokens.get(self.at).cloned();
        self.at += 1;
        token
    }

    fn expect(&mut self, s: &str) -> Option<()> {
        (self.next()?.1 == s).then_some(())
    }

    fn sum(&mut self) -> Option<f64> {
        let mut value = self.product()?;
        while let Some(op @ ("+" | "-")) = self.peek() {
            let add = op == "+";
            self.at += 1;
            let right = self.product()?;
            value = if add { value + right } else { value - right };
        }
        Some(value)
    }

    fn product(&mut self) -> Option<f64> {
        let mut value = self.unary()?;
        while let Some(op @ ("*" | "/")) = self.peek() {
            let times = op == "*";
            self.at += 1;
            let right = self.unary()?;
            value = if times { value * right } else { value / right };
        }
        Some(value)
    }

    fn unary(&mut self) -> Option<f64> {
        self.depth += 1;
        if self.depth > DEPTH {
            return None;
        }
        let value = if self.peek() == Some("-") {
            self.at += 1;
            self.unary().map(|v| -v)
        } else {
            self.value()
        };
        self.depth -= 1;
        value
    }

    fn value(&mut self) -> Option<f64> {
        let (kind, word) = self.next()?;
        match kind {
            Token::Number => word.parse().ok(),
            Token::Cell => {
                let (column, row) = cell(&word)?;
                (self.lookup)(column, row)
            }
            Token::Bracket if word == "(" => {
                let value = self.sum()?;
                self.expect(")")?;
                Some(value)
            }
            Token::Name => {
                let function = self.functions.iter().position(|f| f.eq_ignore_ascii_case(&word))?;
                self.expect("(")?;
                let mut values = Vec::new();
                loop {
                    self.argument(&mut values)?;
                    match self.next()?.1.as_str() {
                        "," => continue,
                        ")" => break,
                        _ => return None,
                    }
                }
                apply(function, &values)
            }
            _ => None,
        }
    }

    fn argument(&mut self, values: &mut Vec<f64>) -> Option<()> {
        let range = self.tokens.get(self.at..self.at + 3).filter(|t| t[0].0 == Token::Cell && t[1].1 == ":" && t[2].0 == Token::Cell).map(|t| (t[0].1.clone(), t[2].1.clone()));
        let Some((from, to)) = range else {
            values.push(self.sum()?);
            return Some(());
        };
        self.at += 3;
        let ((c0, r0), (c1, r1)) = (cell(&from)?, cell(&to)?);
        if (c0.abs_diff(c1) + 1).saturating_mul(r0.abs_diff(r1) + 1) > CELLS {
            return None;
        }
        for row in r0.min(r1)..=r0.max(r1) {
            for column in c0.min(c1)..=c0.max(c1) {
                values.extend((self.lookup)(column, row));
            }
        }
        Some(())
    }
}

/// The mean of the finite `values`, also where their sum is too large for a number.
pub(crate) fn mean(values: &[f64]) -> f64 {
    let (n, sum) = (values.len() as f64, total(values));
    if sum.is_finite() {
        return sum / n;
    }
    // A power of two takes no digits from numbers this large.
    let scale = values.len().next_power_of_two() as f64;
    total(&values.iter().map(|v| v / scale).collect::<Vec<_>>()) / n * scale
}

/// The sum of the finite `values`, exact until its parts are put together: Shewchuk's partials.
pub(crate) fn total(values: &[f64]) -> f64 {
    let (mut above, mut below): (Vec<f64>, Vec<f64>) = values.iter().partition(|v| **v > 0.0);
    let (mut parts, mut sum) = (Vec::<f64>::new(), 0.0);
    // The next value pulls the sum towards zero while one can, so that only a sum too large overflows.
    while let Some(next) = if sum > 0.0 { below.pop().or_else(|| above.pop()) } else { above.pop().or_else(|| below.pop()) } {
        sum = next;
        parts.retain_mut(|part| {
            let (large, small) = if sum.abs() < part.abs() { (*part, sum) } else { (sum, *part) };
            sum = large + small;
            *part = small - (sum - large);
            *part != 0.0
        });
        if !sum.is_finite() {
            return sum;
        }
        parts.push(sum);
    }
    parts.iter().sum()
}

/// The root of the mean of the squares of `values`, squared beside the largest so that none is too large.
fn rms(values: &[f64]) -> f64 {
    let most = values.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    if most == 0.0 { 0.0 } else { most * mean(&values.iter().map(|v| (v / most).powi(2)).collect::<Vec<_>>()).sqrt() }
}

/// Function `index` (sum, mean, min, max, rms, decibels) over `values`; `None` without any, or where one is no finite number.
fn apply(index: usize, values: &[f64]) -> Option<f64> {
    if values.is_empty() || values.iter().any(|v| !v.is_finite()) {
        return None;
    }
    Some(match index {
        0 => total(values),
        1 => mean(values),
        2 => values.iter().copied().fold(f64::INFINITY, f64::min),
        3 => values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        4 => rms(values),
        5 => 20.0 * values[0].log10(),
        _ => return None,
    })
}

/// The value of `source`, its function names `functions`, its cells read through `lookup`; `None` when it does not parse.
pub(crate) fn evaluate(source: &str, functions: &[SharedString], lookup: &dyn Fn(usize, usize) -> Option<f64>) -> Option<f64> {
    let mut parser = Parser { tokens: tokens(source), at: 0, depth: 0, functions, lookup };
    let value = parser.sum()?;
    (parser.at == parser.tokens.len() && value.is_finite()).then_some(value)
}

/// Where a number is too long to write out.
const LONG: f64 = 1e15;

/// A number to read: up to four decimals without trailing zeros, a smaller or very large one in powers of ten, a dash for none.
pub(crate) fn readout(value: f64) -> String {
    if !value.is_finite() {
        return String::from("–");
    }
    if value.abs() >= LONG {
        return format!("{value:.2e}");
    }
    let fixed = format!("{value:.4}");
    match fixed.trim_end_matches('0').trim_end_matches('.') {
        "0" | "-0" if value != 0.0 => format!("{value:.2e}"),
        "-0" => String::from("0"),
        short => short.to_string(),
    }
}

/// The color of a token.
pub(crate) fn tint(kind: Token) -> AdaptiveColor {
    match kind {
        Token::Name => color::syntax_title(),
        Token::Cell => color::syntax_attribute(),
        Token::Number => color::syntax_number(),
        Token::Unknown => color::destructive(),
        Token::Operator | Token::Bracket | Token::Separator => color::muted_foreground(),
    }
}

/// Lucide's function sign.
pub(crate) const FUNCTION: &str = "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2ZM9 17c2 0 2.8-1 2.8-2.8V10c0-2 1-3.3 3.2-3M9 11.2h5.7";

/// The letters typed before function names are suggested.
const STEM: usize = 2;

/// The type of a formula's result.
const RESULT: TypeStyle = TypeStyle { weight: text::LABEL.weight, ..text::CODE };

/// Function names suggest themselves after two letters; a wrong formula says so once Return is pressed or the field is left.
#[component]
pub fn FormulaInput(props: FormulaInputProps, cx: Scope<FormulaInputEvent>) -> impl IntoElement {
    let inline = move || props.variant.get() == FormulaInputVariant::Inline;
    let word = move |at: usize| props.labels.with(|l| l.get(at).filter(|w| says(w)).cloned().unwrap_or_default());
    let function = move |i: usize| props.functions.with(|f| f.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let line = Suggesting::new(props.value);
    let result = computed(move || {
        let source = line.typed.get();
        props.functions.with(|f| evaluate(&source, f, &|_, _| None))
    });
    let stem = move || line.before().iter().rev().take_while(|c| c.is_ascii_alphabetic()).count();
    let matches = computed(move || {
        let (head, stem) = (line.before(), stem());
        if stem < STEM || line.is_closed() {
            return vec![];
        }
        let typed: String = head[head.len() - stem..].iter().collect();
        props.functions.with(|f| f.iter().enumerate().filter(|(_, name)| name.len() > stem && covered(name, &typed).is_some_and(|at| at.start == 0)).map(|(i, _)| i).collect::<Vec<_>>())
    });
    let insert = move |i: usize| cx.emit(FormulaInputEvent::Change(line.replace(untracked(stem), &format!("{}(", untracked(|| function(i))))));
    let (tried, offset) = (signal(false), animated_value(0.0));
    let wrong = computed(move || result.get().is_none() && !line.typed.with(|t| t.trim().is_empty()) && (tried.get() || !line.editing.get()));
    let input = line
        .input(
            move || matches.with(Vec::len),
            move |at| insert(matches.with_untracked(|m| m[at])),
            move |t| {
                tried.set(false);
                cx.emit(FormulaInputEvent::Change(t));
            },
            move |_| match result.get_untracked() {
                Some(value) => cx.emit(FormulaInputEvent::Submit(value)),
                None => {
                    tried.set(true);
                    if wrong.get_untracked() {
                        shake(&offset);
                    }
                }
            },
        )
        .label(props.label)
        .placeholder(move || props.placeholder.get().to_string())
        .auto_capitalize(AutoCapitalize::Characters)
        .auto_correct(false);
    let shown = move || typeset(text(move || result.get().map(readout).unwrap_or_default()).number_of_lines(1), RESULT).tabular_nums();
    let has_result = computed(move || result.with(Option::is_some));
    let field = line
        .frame(field_box(view(), Prop::from(Size::Default), Prop::bind(move || wrong.get()), Prop::from(false)))
        .h(touch_height(field_height(Size::Default)))
        .bind_transform(TransformKind::TranslateX, &offset)
        .child(outline(FUNCTION).text_color(color::muted_foreground))
        .child(entry(input, Prop::from(Size::Default), Prop::bind(move || wrong.get()), Prop::from(false)).font_family(|| text::CODE.font).text_size(|| text::CODE.size))
        .child(when(move || wrong.get(), || icon().glyph(IconGlyph::Alert).variant(IconVariant::Destructive).size(Size::Small)))
        .child(when(
            move || inline() && has_result.get(),
            move || view().flex_row().items_center().gap(space::S3).child(view().w(stroke::BORDER).h(space::S4).bg(color::border)).child(shown()),
        ));
    let read = move |token: ReadSignal<(usize, (Token, String))>, _: ReadSignal<usize>| {
        let kind = move || token.with(|t| t.1.0);
        typeset(text(move || token.with(|t| t.1.1.clone())), text::CODE).text_color(move || tint(kind())).style_when(move || kind() == Token::Unknown, |s| s.underline().text_decoration_wavy())
    };
    let reading = move || {
        let tokens = each(move || line.typed.with(|t| tokens(t).into_iter().enumerate().collect::<Vec<_>>()), |t: &(usize, (Token, String))| t.0, read);
        let heading = move || named(move || word(1), move || typeset(text(move || word(1)), text::BODY).text_color(color::muted_foreground));
        view()
            .flex_row()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(space::S2)
            .min_h(space::S5)
            .child(view().flex_row().flex_wrap().flex_shrink(1.0).gap_x(space::S1_5).child(tokens))
            .child(when(move || has_result.get(), move || view().flex_row().items_center().gap(space::S2).child(heading()).child(shown())))
    };
    let option = move |i: ReadSignal<usize>, at: ReadSignal<usize>| {
        let does = move || props.descriptions.with(|d| d.get(i.get()).cloned().unwrap_or_default());
        line.row(at, AccessibilityRole::Option, move || function(i.get()), move || insert(i.get_untracked()))
            .child(typeset(text(move || function(i.get())), text::CODE).flex_shrink_0().text_color(|| tint(Token::Name)))
            .child(view().flex_grow(1.0).flex_shrink(1.0).child(named(does, move || typeset(text(does).number_of_lines(1), text::CAPTION).text_right().text_color(color::muted_foreground))))
            .child(line.key(at))
    };
    let suggested = computed(move || matches.with(|m| !m.is_empty()));
    let list = move || line.list(props.label, AccessibilityRole::Listbox, false, move || line.close(), each(move || matches.get(), |i: &usize| *i, option));
    view()
        .w_full()
        .gap(space::S2)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(field)
        .child(when(move || wrong.get() && !word(0).is_empty(), move || hint_line(text(move || word(0)), Prop::from(true))))
        .child(when(move || !inline() && !wrong.get(), reading))
        .child(when(move || suggested.get(), list))
}

#[cfg(test)]
mod tests {
    use super::{apply, evaluate, mean, readout, total};

    #[test]
    fn huge_numbers_have_a_mean_and_a_sum_within_reach() {
        let near = |a: Option<f64>, b: f64| a.is_some_and(|a| (a - b).abs() <= b.abs() * 1e-9);
        assert!(near(apply(1, &[1e308, 1e308]), 1e308));
        assert!(near(apply(0, &[1e308, 1e308, -1e308, -1e308]), 0.0));
        assert!(near(apply(4, &[1e200, -1e200]), 1e200));
    }

    #[test]
    fn values_with_their_opposites_come_to_nothing_in_any_order() {
        let mut values: Vec<f64> = [1e308, 1e308, 1e308, f64::MAX, 0.1, 5e-324, 1e16, 3.7e-200].iter().flat_map(|v| [*v, -*v]).collect();
        for at in 0..values.len() * values.len() {
            let len = values.len();
            values.swap(at % len, at * 7 % len);
            assert_eq!((total(&values), mean(&values)), (0.0, 0.0), "{values:?}");
        }
        assert_eq!((total(&[1e308, 1e308, 1e308, -1e308, -1e308, -1e308]), total(&[1e16, 1.0, -1e16])), (0.0, 1.0));
    }

    #[test]
    fn the_mean_of_one_value_many_times_is_that_value() {
        for value in [f64::MAX, -f64::MAX, 1e308, 0.1, 5e-324] {
            for n in [1, 2, 3, 4, 5, 8, 1000] {
                let many = mean(&vec![value; n]);
                assert!((many / value - 1.0).abs() <= f64::EPSILON, "{n} times {value:e} has the mean {many:e}");
            }
        }
        assert_eq!((total(&[f64::MAX; 3]), mean(&[f64::MAX; 3])), (f64::INFINITY, f64::MAX));
    }

    #[test]
    fn no_function_passes_over_what_is_no_number() {
        let names = ["SUM", "AVG", "MIN", "MAX", "RMS", "DB"].map(Into::into);
        for name in &names {
            for odd in ["0/0", "1/0", "-1/0"] {
                for list in [odd.to_string(), format!("{odd}, 1"), format!("1, {odd}"), format!("1, {odd}, 2")] {
                    let source = format!("{name}({list})");
                    assert_eq!(evaluate(&source, &names, &|_, _| None), None, "{source}");
                }
            }
        }
    }

    #[test]
    fn every_result_reads_short_and_close() {
        // Past 1.79e308 the rounded digits stand for no `f64`.
        for value in (0..u64::MAX).step_by(4_503_599_627_370_449).map(f64::from_bits).filter(|v| v.abs() < 1.79e308) {
            let shown = readout(value);
            assert!(shown.len() <= 21, "{value:e} reads {shown}");
            let back: f64 = shown.parse().unwrap();
            assert!((back - value).abs() <= value.abs() * 0.01 + 0.000_05, "{value:e} reads {shown}");
        }
        assert_eq!([0.0, -0.0, 1200.5, 0.00001].map(readout), ["0", "0", "1200.5", "1.00e-5"]);
    }
}
