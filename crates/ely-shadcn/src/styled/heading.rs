//! 0060 Heading: the title of a section, a page or a landing page, with a count after it.

use nsh_core::prelude::*;

use crate::{
    styled::{
        look::says,
        text::{measure, resized},
    },
    tokens::{TypeStyle, color, space, text},
};

/// The look of a [`Heading`]; `section` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum HeadingVariant {
    /// The title of a section, 20 pt; screen readers hear level 2.
    #[default]
    Section,
    /// The title of the page, 30 pt; level 1.
    Title,
    /// The headline of a landing page, 48 pt; level 1.
    Display,
}

/// The props of [`Heading`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HeadingProps {
    /// The title; screen readers hear it as a heading.
    pub text: Prop<SharedString>,
    /// A count or a number after the title, in muted type; empty shows none.
    #[prop(default)]
    pub index: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<HeadingVariant>,
}

/// The type of `variant` and its level.
fn face(variant: HeadingVariant) -> (TypeStyle, u32) {
    match variant {
        HeadingVariant::Section => (text::H2, 2),
        HeadingVariant::Title => (text::H1, 1),
        HeadingVariant::Display => (text::DISPLAY, 1),
    }
}

/// Whether a line may break between `a` and `b`: around the characters of the scripts written without spaces, but not before a closing mark nor after an opening one.
fn breaks(a: char, b: char) -> bool {
    let wide = |c: char| matches!(c, '\u{3001}'..='\u{30FF}' | '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' | '\u{FF01}'..='\u{FF60}' | '\u{20000}'..='\u{3FFFF}');
    (wide(a) || wide(b)) && !"、。，．！？：；）］｝〉》」』】〕".contains(b) && !"（［｛〈《「『【〔".contains(a)
}

/// The parts of `words` that no line may break.
fn unbroken(words: &str) -> impl Iterator<Item = &str> {
    words.split_whitespace().flat_map(|word| {
        let cuts = word.char_indices().zip(word.chars().skip(1)).filter(|((_, a), b)| breaks(*a, *b)).map(|((at, a), _)| at + a.len_utf8());
        let ends = cuts.chain([word.len()]);
        ends.scan(0, |from, to| Some(&word[std::mem::replace(from, to)..to]))
    })
}

/// How much narrower than a word a line may be before the word counts as cut: layout rounds to device pixels.
const ROUNDING: f32 = 0.5;

/// A heading that wraps between words and shrinks until its longest word fits the width given.
#[component]
pub fn Heading(props: HeadingProps) -> impl IntoElement {
    let face = move || face(props.variant.get());
    let room = signal(f32::INFINITY);
    let need = computed(move || {
        let widest = |words: &SharedString| unbroken(words).map(|w| measure(w, face().0)).fold(0.0, f32::max);
        props.text.with(widest).max(props.index.with(widest))
    });
    let fit = computed(move || if room.get() + ROUNDING >= need.get() { 1.0 } else { room.get() / (need.get() + ROUNDING) });
    let line = move |words: Prop<SharedString>| {
        let style = move || {
            let style = face().0;
            TypeStyle { size: style.size * fit.get(), line_height: style.line_height * fit.get(), ..style }
        };
        resized(text(words), style).flex_shrink(1.0).min_w(auto()).max_w(relative(1.0))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Header)
        .accessibility_level(move || face().1)
        .label(props.text)
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .min_h(auto())
        .on_layout(move |frame: &Bounds<Points>| room.set(frame.size.width.0))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_start()
                .gap(space::S2)
                .child(line(props.text).text_color(color::foreground))
                .child(dynamic(move || props.index.with(|i| says(i)).then(|| line(props.index).tabular_nums().text_color(color::muted_foreground)))),
        )
        // As wide as the longest word at full size, so that the room measured does not follow the size chosen for it.
        .child(view().h(space::S0).w(move || px(need.get())).max_w(relative(1.0)))
}
