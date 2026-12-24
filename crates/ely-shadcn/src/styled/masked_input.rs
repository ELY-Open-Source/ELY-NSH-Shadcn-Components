//! 0022 MaskedInput: digits typed into a fixed pattern, its own characters and the places still empty muted.

use std::ops::Range;

use nsh_core::{AutoCapitalize, KeyboardType, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        look::says,
        text_field::{caption, entry, entry_type, field_box, field_height, hint_line, shake},
    },
    tokens::{color, space},
};

/// The props of [`MaskedInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MaskedInputProps {
    /// The label above the box; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The digits typed, without the pattern's fixed characters; the field keeps them until the app sets others.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The pattern: `#` takes a digit, any other character is fixed (`+1 (###) ###-####`).
    pub mask: Prop<SharedString>,
    /// The line under the box: help, or the error while `invalid`.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// The box height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No editing.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The value is wrong: the box and hint take the error color and the box shakes once as it turns on.
    #[prop(default)]
    pub invalid: Prop<bool>,
}

/// What a [`MaskedInput`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MaskedInputEvent {
    /// The digits changed: the new digits.
    Change(String),
    /// The last place was filled: the whole text, fixed characters included.
    Complete(String),
}

/// What a place for a digit is written as in the pattern.
const SLOT: char = '#';
/// What a place shows while it is empty.
const BLANK: char = '_';

/// `digits` laid into `mask` up to the last digit, fixed characters included.
fn format(mask: &str, digits: &str) -> String {
    let mut digits = digits.chars();
    let mut shown = String::new();
    let mut pending = String::new();
    for c in mask.chars() {
        if c != SLOT {
            pending.push(c);
            continue;
        }
        let Some(d) = digits.next() else { break };
        shown.push_str(&pending);
        pending.clear();
        shown.push(d);
    }
    shown
}

/// How many digits `mask` takes.
fn places(mask: &str) -> usize {
    mask.chars().filter(|c| *c == SLOT).count()
}

/// The digits typed in `text`, which holds `mask`'s fixed characters between them: a digit among those is not a typed one.
fn typed_in(mask: &str, text: &str) -> String {
    let (mut rest, mut digits, mut passing) = (text, String::new(), true);
    for c in mask.chars() {
        if c != SLOT {
            passing = passing && rest.starts_with(c);
            rest = if passing { &rest[c.len_utf8()..] } else { rest };
            continue;
        }
        passing = true;
        let Some(at) = rest.find(|c: char| c.is_ascii_digit()) else { break };
        digits.push_str(&rest[at..=at]);
        rest = &rest[at + 1..];
    }
    digits
}

/// How many characters `a` and `b` share from their start.
fn shared(a: impl Iterator<Item = char>, b: impl Iterator<Item = char>) -> usize {
    a.zip(b).take_while(|(a, b)| a == b).count()
}

/// The places of `shown` that an edit into `text` took out, none for another edit; among like characters the last at the end, else a fixed one of `mask`, since the text does not say which.
fn taken_out(mask: &str, shown: &str, text: &str) -> Option<Range<usize>> {
    let left = text.chars().count();
    let gone = shown.chars().count().checked_sub(left).filter(|gone| *gone > 0)?;
    let last = shared(shown.chars(), text.chars());
    let first = left - shared(shown.chars().rev(), text.chars().rev());
    let fixed = |at: &usize| mask.chars().skip(*at).take(gone).all(|c| c != SLOT);
    let at = if last == left { last } else { (first..=last).find(fixed).unwrap_or(last) };
    (first <= last).then_some(at..at + gone)
}

/// The digits of `piece`, put in where `mask` goes on as `rest` with `room` digits free: all of them, unless it brings fixed characters along.
fn put_in(rest: &str, piece: &str, room: usize) -> String {
    let digits: String = piece.chars().filter(char::is_ascii_digit).collect();
    let marked = piece.chars().any(|c| !c.is_ascii_digit() && rest.contains(c));
    // A single digit is a key pressed, in a full field too.
    if marked || digits.len() > room.max(1) { typed_in(rest, piece) } else { digits }
}

/// The digits once `shown`, which holds `digits`, was edited into `text`: one no shorter that reads as the field writes it is taken as it is, what stays keeps its places, and fixed characters taken out alone take the digit before them along.
fn edited(mask: &str, shown: &str, text: &str, digits: &str) -> String {
    let digit = |at: usize| places(&mask.chars().take(at).collect::<String>());
    if let Some(gone) = taken_out(mask, shown, text) {
        let (from, to) = (digit(gone.start), digit(gone.end));
        let from = if from == to { from.saturating_sub(1) } else { from };
        return [&digits[..from], &digits[to..]].concat();
    }
    let (was, is) = (shown.chars().count(), text.chars().count());
    let whole = typed_in(mask, text);
    if is >= was && format(mask, &whole) == text {
        return whole;
    }
    let start = shared(shown.chars(), text.chars());
    let after = shared(shown.chars().rev(), text.chars().rev()).min(was.min(is) - start);
    let (left, right) = (&digits[..digit(start)], &digits[digit(was - after)..]);
    let rest: String = mask.chars().skip(start).collect();
    let piece: String = text.chars().skip(start).take(is - after - start).collect();
    let all = places(mask);
    [left, &put_in(&rest, &piece, all - left.len() - right.len()), right].concat().chars().take(all).collect()
}

/// What the character of `mask` at `at` shows over the text `shown`, and whether it is a typed digit.
fn cell(mask: &str, shown: &str, at: usize) -> (char, bool) {
    let fixed = mask.chars().nth(at).unwrap_or_default();
    match shown.chars().nth(at) {
        Some(typed) => (typed, fixed == SLOT),
        None => (if fixed == SLOT { BLANK } else { fixed }, false),
    }
}

/// A number pad field that writes the pattern's fixed characters itself; backspace over one removes the digit before it.
#[component]
pub fn MaskedInput(props: MaskedInputProps, cx: Scope<MaskedInputEvent>) -> impl IntoElement {
    let (mask, invalid, size) = (props.mask, props.invalid, props.size);
    let digits = signal(String::new());
    effect(move || digits.set(props.value.with(|v| v.chars().filter(char::is_ascii_digit).take(mask.with(|m| places(m))).collect())));
    let shown = computed(move || mask.with(|m| digits.with(|d| format(m, d))));
    // The text the native field holds: the binding sends only a value that differs from its last one.
    let held = signal(shown.get_untracked());
    effect(move || held.set(shown.get()));
    let offset = animated_value(0.0);
    effect(move || {
        if invalid.get() {
            shake(&offset);
        }
    });
    let field = nsh_base::input()
        .value(move || held.get())
        .label(props.label)
        .disabled(props.disabled)
        .keyboard_type(KeyboardType::Number)
        .auto_capitalize(AutoCapitalize::None)
        .auto_correct(false)
        .on_change(move |text: &str| {
            let m = mask.get();
            let before = digits.get_untracked();
            let next = edited(&m, &shown.get_untracked(), text, &before);
            if next == before {
                held.set(text.to_owned());
                spawn(async move { held.set(shown.get_untracked()) });
                return;
            }
            digits.set(next.clone());
            cx.emit(MaskedInputEvent::Change(next.clone()));
            if !next.is_empty() && next.len() == places(&m) {
                let filled = format(&m, &next);
                let rest = m.chars().skip(filled.chars().count());
                cx.emit(MaskedInputEvent::Complete(filled.chars().chain(rest).collect()));
            }
        });
    // The pattern is drawn over the field's own text, which only holds the caret and the selection.
    let pattern = dynamic(move || {
        let character = move |at: usize| {
            let here = move || mask.with(|m| shown.with(|s| cell(m, s, at)));
            text(move || here().0.to_string()).text_color(move || if here().1 { color::foreground() } else { color::muted_foreground() })
        };
        text("")
            .children((0..mask.with(|m| m.chars().count())).map(character))
            .absolute()
            .left(space::S0)
            .number_of_lines(1)
            .font_family(entry_type(Size::Default).font)
            .text_size(move || entry_type(size.get()).size)
            .tabular_nums()
            .pointer_events(PointerEvents::None)
            .accessibility_elements_hidden(true)
    });
    view()
        .gap(space::S2)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(
            field_box(view(), size, invalid, props.disabled)
                .h(move || touch_height(field_height(size.get())))
                .bind_transform(TransformKind::TranslateX, &offset)
                .child(view().flex_1().h_full().justify_center().child(entry(field, size, invalid).w_full().tabular_nums().text_color(|| AdaptiveColor::TRANSPARENT)).child(pattern))
                .child(dynamic(move || invalid.get().then(|| icon().glyph(IconGlyph::Alert).variant(IconVariant::Destructive).size(Size::Small)))),
        )
        .child(dynamic(move || props.hint.with(|h| says(h)).then(|| hint_line(text(props.hint), invalid))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_fill_the_places_and_the_fixed_characters_between_them() {
        assert_eq!(format("+1 (###) ###-####", "5550"), "+1 (555) 0");
        assert_eq!(format("####-##-##", "2026"), "2026");
        assert_eq!(format("####-##-##", "20261"), "2026-1");
    }

    #[test]
    fn a_fixed_digit_is_not_a_typed_one() {
        assert_eq!(typed_in("##-##", "1a2-3456"), "1234");
        assert_eq!(typed_in("+1 (###) ###-####", "+1 (555) 0148"), "5550148");
        assert_eq!(typed_in("+1 (###) ###-####", "+1 555 014 8920"), "5550148920");
        assert_eq!(typed_in("+1 (###) ###-####", "1"), "1");
        assert_eq!(typed_in("+1 (###) ###-####", "+1 ("), "");
    }

    #[test]
    fn a_fixed_character_taken_out_takes_the_digit_before_it() {
        for mask in ["##/##", "+1 (###) ###-####", "(##)", "#--#"] {
            for count in 1..=places(mask) {
                let digits: String = "9876543210".chars().take(count).collect();
                let shown = format(mask, &digits);
                for (at, fixed) in mask.chars().enumerate().take(shown.chars().count()) {
                    let left: String = shown.chars().enumerate().filter(|(i, _)| *i != at).map(|(_, c)| c).collect();
                    if fixed == SLOT || typed_in(mask, &left) != digits {
                        continue;
                    }
                    assert!(taken_out(mask, &shown, &left).is_some());
                    let before = places(&mask.chars().take(at).collect::<String>());
                    let mut want = digits.clone();
                    if before > 0 {
                        want.remove(before - 1);
                    }
                    assert_eq!(edited(mask, &shown, &left, &digits), want, "{shown:?} less the character at {at}");
                }
            }
        }
    }

    #[test]
    fn digits_typed_fast_take_nothing_out() {
        assert_eq!(taken_out("####-##-##", "2026-12-09", "202612095"), None);
        assert_eq!(taken_out("####-##-##", "2026-12", "2026-120"), None);
        assert_eq!(taken_out("####-##-##", "2026-12", "202612"), Some(4..5));
    }

    #[test]
    fn only_typed_digits_stand_out_of_the_pattern() {
        let row: Vec<(char, bool)> = (0..5).map(|at| cell("##/##", "12/3", at)).collect();
        assert_eq!(row, [('1', true), ('2', true), ('/', false), ('3', true), ('_', false)]);
        assert_eq!(cell("##/##", "", 2), ('/', false));
    }

    #[test]
    fn a_fixed_digit_is_never_read_as_typed_once_a_piece_is_taken_out() {
        let (mask, digits) = ("+1 (###) ###-####", "5550148920");
        let shown = super::format(mask, digits);
        assert_eq!(super::edited(mask, &shown, &shown[1..], digits), digits);
        assert_eq!(super::edited(mask, &shown, &shown[2..], digits), digits);
        assert_eq!(super::edited(mask, &shown, &shown[5..], digits), "550148920");
        assert_eq!(super::edited(mask, &shown, &shown[..shown.len() - 1], digits), "555014892");
        assert_eq!(super::edited(mask, "", "1", ""), "1");
    }

    #[test]
    fn a_deletion_among_like_digits_is_the_fixed_one_unless_at_the_end() {
        let (mask, shown) = ("#1##", super::format("#1##", "213"));
        assert_eq!(shown, "2113");
        assert_eq!(super::edited(mask, &shown, "213", "213"), "13");
        assert_eq!(super::edited(mask, "211", "21", "21"), "2");
        assert_eq!(super::edited("##", "77", "7", "77"), "7");
    }

    /// Patterns with fixed digits before, between and after the places, and one without.
    const MASKS: [&str; 8] = ["#-1##", "#1##", "1#2#", "#11#", "##1", "+1 (##) #", "#2#1#", "##/##"];

    /// Every text of `n` letters or fewer of `letters`.
    fn words(letters: &str, n: usize) -> Vec<String> {
        let mut all = vec![String::new()];
        let mut from = 0;
        for _ in 0..n {
            let to = all.len();
            for i in from..to {
                all.extend(letters.chars().map(|c| format!("{}{c}", all[i])).collect::<Vec<_>>());
            }
            from = to;
        }
        all
    }

    /// The digits `shown` holds once `typed` really took the place of its characters `gone`.
    fn really(mask: &str, shown: &str, gone: Range<usize>, typed: Option<char>) -> String {
        let cells: Vec<(char, bool)> = shown.chars().zip(mask.chars().map(|c| c == SLOT)).collect();
        let digits = |cells: &[(char, bool)]| cells.iter().filter(|c| c.1).map(|c| c.0).collect::<String>();
        let (mut left, right) = (digits(&cells[..gone.start]), digits(&cells[gone.end..]));
        if typed.is_none() && cells[gone].iter().all(|c| !c.1) {
            left.pop();
        }
        left.extend(typed.filter(char::is_ascii_digit));
        (left + &right).chars().take(places(mask)).collect()
    }

    #[test]
    fn every_edit_at_every_place_gives_the_digits_it_really_left() {
        let mut wrong = Vec::new();
        for mask in MASKS {
            for digits in words("12", places(mask)) {
                let shown = super::format(mask, &digits);
                let count = shown.chars().count();
                // By the text it leaves: how much each edit changes and the digits it really leaves.
                let mut edits = std::collections::BTreeMap::<String, Vec<(usize, String)>>::new();
                for start in 0..=count {
                    for end in start..=count {
                        for typed in [None, Some('1'), Some('2'), Some('9'), Some('x')] {
                            if start == end && typed.is_none() {
                                continue;
                            }
                            let text = shown.chars().take(start).chain(typed).chain(shown.chars().skip(end)).collect();
                            edits.entry(text).or_default().push((end - start + usize::from(typed.is_some()), really(mask, &shown, start..end, typed)));
                        }
                    }
                }
                for (text, left) in edits {
                    let least = left.iter().map(|l| l.0).min().unwrap();
                    let could: std::collections::BTreeSet<_> = left.into_iter().filter(|l| l.0 == least).map(|l| l.1).collect();
                    let grown = text.chars().count() > count;
                    assert!(!grown || could.len() == 1, "a character typed into {shown:?} leaves {could:?}");
                    let got = super::edited(mask, &shown, &text, &digits);
                    if !could.contains(&got) {
                        wrong.push(format!("{mask} {shown:?} into {text:?}: {got:?}, not {could:?}"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{} edits: {:#?}", wrong.len(), &wrong[..wrong.len().min(12)]);
    }

    #[test]
    fn a_whole_text_pasted_over_any_other_gives_its_digits() {
        for mask in MASKS {
            let full: Vec<String> = words("12", places(mask)).into_iter().filter(|d| d.len() == places(mask)).collect();
            for next in &full {
                let text = super::format(mask, next);
                assert_eq!(super::edited(mask, "", &text, ""), *next, "{mask} {text:?}");
                for before in &words("12", places(mask)) {
                    let shown = super::format(mask, before);
                    assert_eq!(super::edited(mask, &shown, &text, before), *next, "{mask} {shown:?} into {text:?}");
                }
            }
        }
    }
}
