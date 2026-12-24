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

/// The digits once `shown`, which holds `digits`, was edited into `text`: fixed characters taken out take the digit before them along.
fn edited(mask: &str, shown: &str, text: &str, digits: &str) -> String {
    let Some(gone) = taken_out(mask, shown, text) else { return typed_in(mask, text) };
    let digit = |at: usize| places(&mask.chars().take(at).collect::<String>());
    let (mut from, to) = (digit(gone.start), digit(gone.end));
    if from == to {
        from = from.saturating_sub(1);
    }
    digits.chars().enumerate().filter(|(at, _)| !(from..to).contains(at)).map(|(_, d)| d).collect()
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
}
