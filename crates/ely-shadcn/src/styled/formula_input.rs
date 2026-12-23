//! 0262 FormulaInput: an expression line over the readings, its tokens laid out as a parse tape and the result rolling in (reference image 9 db.query console, image 3 TEXTFIELD).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconGlyph, icon,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        text::typeset,
        text_field::{caption, shake},
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`FormulaInput`]; `field` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FormulaInputVariant {
    /// The line, the parse tape under it and the result below.
    #[default]
    Field,
    /// The result at the end of the line; no tape.
    Inline,
}

/// The props of [`FormulaInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormulaInputProps {
    /// The label above the line, shown upper case; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The expression; the field keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Shown while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The six function names, in the order sum, mean, minimum, maximum, root mean square, decibels.
    #[prop(default)]
    pub functions: Prop<Vec<SharedString>>,
    /// What each function does, shown beside it in the suggestions.
    #[prop(default)]
    pub descriptions: Prop<Vec<SharedString>>,
    /// The words: the syntax error, the result heading.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FormulaInputVariant>,
}

/// What a [`FormulaInput`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FormulaInputEvent {
    /// The expression changed: the new text.
    Change(String),
    /// Return was pressed on an expression that evaluates: its result.
    #[args(result)]
    Submit(f64),
}

/// What a token of an expression is.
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
    let column = letters.chars().try_fold(0usize, |n, c| c.is_ascii_alphabetic().then(|| n * 26 + (c.to_ascii_uppercase() as usize - 'A' as usize + 1)))?;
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

/// A recursive-descent reader of one expression.
struct Parser<'a> {
    tokens: Vec<(Token, String)>,
    at: usize,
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
        if self.peek() == Some("-") {
            self.at += 1;
            return Some(-self.unary()?);
        }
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
        for row in r0.min(r1)..=r0.max(r1) {
            for column in c0.min(c1)..=c0.max(c1) {
                values.extend((self.lookup)(column, row));
            }
        }
        Some(())
    }
}

/// Function `index` (sum, mean, min, max, rms, decibels) over `values`.
fn apply(index: usize, values: &[f64]) -> Option<f64> {
    let n = values.len() as f64;
    if values.is_empty() {
        return None;
    }
    Some(match index {
        0 => values.iter().sum(),
        1 => values.iter().sum::<f64>() / n,
        2 => values.iter().copied().fold(f64::INFINITY, f64::min),
        3 => values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        4 => (values.iter().map(|v| v * v).sum::<f64>() / n).sqrt(),
        5 => 20.0 * values[0].log10(),
        _ => return None,
    })
}

/// The value of `source`, its function names `functions`, its cells read through `lookup`; `None` when it does not parse.
pub(crate) fn evaluate(source: &str, functions: &[SharedString], lookup: &dyn Fn(usize, usize) -> Option<f64>) -> Option<f64> {
    let mut parser = Parser { tokens: tokens(source), at: 0, functions, lookup };
    let value = parser.sum()?;
    (parser.at == parser.tokens.len() && value.is_finite()).then_some(value)
}

/// A number as a readout: up to four decimals, no trailing zeros.
pub(crate) fn readout(value: f64) -> String {
    let fixed = format!("{value:.4}");
    fixed.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// The color of a token on the tape.
fn ink(kind: Token) -> AdaptiveColor {
    match kind {
        Token::Name => color::accent(),
        Token::Cell => color::primary(),
        Token::Number => color::foreground(),
        Token::Unknown => color::destructive(),
        _ => color::muted_foreground(),
    }
}

/// An expression line: the tokens drop onto a tape as they parse, function names suggest themselves after two letters, the result rolls up when it changes and an error shakes the line.
#[component]
pub fn FormulaInput(props: FormulaInputProps, cx: Scope<FormulaInputEvent>) -> impl IntoElement {
    let inline = move || props.variant.get() == FormulaInputVariant::Inline;
    let typed = signal(props.value.get_untracked().to_string());
    effect(move || typed.set(props.value.get().to_string()));
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let value = computed(move || {
        let source = typed.get();
        props.functions.with(|f| evaluate(&source, f, &|_, _| None))
    });
    let failed = move || !typed.with(|t| t.trim().is_empty()) && value.get().is_none();
    let caret = signal(0usize);
    let pick = signal(0usize);
    let prefix = move || {
        typed.with(|t| {
            let head: String = t.chars().take(caret.get()).collect();
            let start = head.rfind(|c: char| !c.is_ascii_alphabetic()).map_or(0, |i| i + 1);
            head[start..].to_string()
        })
    };
    let matches = computed(move || {
        let stem = prefix();
        if stem.len() < 2 {
            return Vec::new();
        }
        props.functions.with(|f| f.iter().enumerate().filter(|(_, name)| name.to_uppercase().starts_with(&stem.to_uppercase()) && name.len() > stem.len()).map(|(i, _)| i).collect::<Vec<_>>())
    });
    let field = element_ref();
    let insert = move |index: usize| {
        let Some(name) = props.functions.with_untracked(|f| f.get(index).cloned()) else { return };
        let stem = prefix().chars().count();
        let at = caret.get_untracked();
        let next = typed.with_untracked(|t| {
            let chars: Vec<char> = t.chars().collect();
            chars[..at - stem].iter().collect::<String>() + &name + "(" + &chars[at..].iter().collect::<String>()
        });
        let to = (at - stem + name.chars().count() + 1) as u32;
        typed.set(next.clone());
        cx.emit(FormulaInputEvent::Change(next));
        field.set_selection(to, to);
        caret.set(to as usize);
        pick.set(0);
    };
    let offset = animated_value(0.0);
    let roll = animated_value(0.0);
    effect(move || {
        if value.get().is_some() && !reduce_motion() {
            roll.keyframes([Keyframe::new(space::S3.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
        }
    });
    let focused = signal(false);
    let rule = animated_value(0.0);
    effect(move || animate(&rule, if focused.get() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let input = nsh_base::input()
        .value(typed)
        .label(props.label)
        .placeholder(move || props.placeholder.get().to_string())
        .element_ref(&field)
        .submit_behavior(SubmitBehavior::Submit)
        .auto_capitalize(AutoCapitalize::Characters)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_selection_change(move |s: &Selection| caret.set(s.end as usize))
        .on_change(move |t: &str| {
            typed.set(t.to_string());
            pick.set(0);
            cx.emit(FormulaInputEvent::Change(t.to_string()));
        })
        .on_key_press(move |key: &str| {
            let count = matches.with_untracked(Vec::len);
            if count == 0 {
                return;
            }
            match key {
                "ArrowDown" => pick.update(|p| *p = (*p + 1) % count),
                "ArrowUp" => pick.update(|p| *p = (*p + count - 1) % count),
                "Tab" => insert(matches.with_untracked(|m| m[pick.get_untracked().min(count - 1)])),
                _ => {}
            }
        })
        .on_submit(move |_: &str| {
            if let Some(i) = matches.with_untracked(|m| m.get(pick.get_untracked()).copied()) {
                insert(i);
                return;
            }
            match value.get_untracked() {
                Some(v) => cx.emit(FormulaInputEvent::Submit(v)),
                None => shake(&offset),
            }
        })
        .flex_1()
        .min_w(space::S0)
        .h_full()
        .font_family(text::INPUT.font)
        .text_size(text::INPUT.size)
        .text_color(color::card_foreground)
        .placeholder_color(move || nsh_core::prelude::color(color::muted_foreground()))
        .caret_color(move || nsh_core::prelude::color(color::ring()));
    let result = move || typeset(text(move || value.get().map(readout).unwrap_or_default()), text::TITLE).text_color(color::foreground).bind_transform(TransformKind::TranslateY, &roll);
    let line = view()
        .relative()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .h(touch_height(size::CONTROL_LARGE))
        .px(space::S3)
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .bg(color::card)
        .border_color(move || if failed() { color::destructive() } else { color::input() })
        .focus_within(|s| s.border_color(color::ring))
        .bind_transform(TransformKind::TranslateX, &offset)
        .child(view().size(size::ICON).items_center().justify_center().rounded(radius::KEY).bg(color::inverse).text_color(color::inverse_foreground).child(icon().glyph(IconGlyph::Edit).size(crate::Size::Small)))
        .child(input)
        .child(when(move || inline() && value.get().is_some(), move || view().flex_row().items_center().gap(space::S2).child(view().w(stroke::HAIRLINE).h(space::S5).bg(color::border)).child(result())))
        .child(view().absolute().left(space::S0).right(space::S0).bottom(space::S0).h(stroke::HAIRLINE).bg(color::accent).origin_left().pointer_events(PointerEvents::None).bind_transform(TransformKind::ScaleX, &rule));
    let tape = move || each(
        move || typed.with(|t| tokens(t).into_iter().enumerate().collect::<Vec<_>>()),
        |t: &(usize, (Token, String))| (t.0, t.1.1.clone()),
        move |t: ReadSignal<(usize, (Token, String))>, _: ReadSignal<usize>| {
            let (kind, word) = t.with_untracked(|t| t.1.clone());
            let drop = animated_value(if reduce_motion() { 0.0 } else { -space::S2.0 });
            animate(&drop, 0.0, motion::FAST, motion::OUT);
            typeset(text(word), text::BODY)
                .px(space::S1)
                .rounded(radius::KEY)
                .border(stroke::HAIRLINE)
                .border_color(move || if kind == Token::Name { color::accent() } else { color::border() })
                .text_color(move || ink(kind))
                .bind_transform(TransformKind::TranslateY, &drop)
        },
    );
    let suggestions = move || each(
        move || matches.get(),
        |i: &usize| *i,
        move |i: ReadSignal<usize>, at: ReadSignal<usize>| {
            let index = i.get_untracked();
            let hot = move || pick.get() == at.get();
            state_transition(
                nsh_base::button()
                    .accessibility_label(move || props.functions.with(|f| f.get(index).cloned()))
                    .on_press(move || insert(index))
                    .flex_row()
                    .items_center()
                    .gap(space::S3)
                    .min_h(touch_height(size::CONTROL))
                    .px(space::S3)
                    .bg(move || if hot() { color::muted() } else { AdaptiveColor::TRANSPARENT })
                    .child(view().w(stroke::BORDER).h(space::S4).bg(move || if hot() { color::accent() } else { AdaptiveColor::TRANSPARENT }))
                    .child(typeset(text(move || props.functions.with(|f| f.get(index).cloned().unwrap_or_default())), text::LABEL).w(space::S8).text_color(color::foreground))
                    .child(typeset(text(move || props.descriptions.with(|d| d.get(index).cloned().unwrap_or_default())), text::BODY).flex_1().text_color(color::muted_foreground)),
            )
        },
    );
    view()
        .w_full()
        .gap(space::S2)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(line)
        .child(when(move || !matches.with(Vec::is_empty), move || view().py(space::S1).rounded(radius::MICRO).border(stroke::BORDER).border_color(color::foreground).bg(color::popover).child(suggestions())))
        .child(when(move || !inline(), move || view().flex_row().flex_wrap().gap(space::S1).min_h(space::S4).child(tape())))
        .child(when(failed, move || typeset(text(move || word(0)), text::BODY).text_color(color::destructive)))
        .child(when(
            move || !inline() && value.get().is_some(),
            move || view().flex_row().items_end().gap(space::S3).overflow_hidden().child(typeset(text(move || word(1)), text::LABEL).text_color(color::muted_foreground)).child(result()),
        ))
}
