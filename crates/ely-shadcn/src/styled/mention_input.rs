//! 0258 MentionInput: a comment field where @ lists the people to notify; those named in the text stand under it.

use std::ops::Range;

use nsh_core::{
    RevealOptions, ScrollAlignment,
    element::{LinkedSignal, linked_signal},
    keymap::When,
    prelude::*,
};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        badge::{BadgeVariant, badge},
        icon::{IconGlyph, IconVariant, icon},
        look::{appear, named, row, says},
        text::typeset,
        text_field::{caption, entry, field_box, field_height, hint_line},
    },
    tokens::{TypeStyle, color, radius, shadow, space, stroke, text},
};

/// The look of a [`MentionInput`]; `field` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MentionInputVariant {
    /// One line, the people listed below it.
    #[default]
    Field,
    /// A message box of three lines, the people listed above it.
    Composer,
}

/// The props of [`MentionInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MentionInputProps {
    /// The label above the field; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The text; the field keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Shown while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The people who can be mentioned.
    #[prop(default)]
    pub people: Prop<Vec<SharedString>>,
    /// Each person's role, in the order of `people`.
    #[prop(default)]
    pub roles: Prop<Vec<SharedString>>,
    /// The words, in order: the line while nobody matches, and the hint under the field while nobody is mentioned.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<MentionInputVariant>,
}

/// What a [`MentionInput`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MentionInputEvent {
    /// The text changed: the new text.
    Change(String),
    /// A person was mentioned: their index in `people`.
    #[args(index)]
    Mention(u32),
    /// Return was pressed with no list open: the text.
    Submit(String),
}

/// The widest a list of suggestions gets, and the tallest before it scrolls, the next row half in view.
const WIDEST: f32 = space::S16.0 * 5.0;
const TALLEST: Points = Points(space::S8.0 * 6.5 + space::S1.0);

/// A text field with a list of suggestions: its text, the caret in UTF-16 units, whether it is being edited, the text the list was closed on, the highlighted row and where the list goes.
#[derive(Clone, Copy)]
pub(crate) struct Suggesting {
    pub(crate) typed: LinkedSignal<SharedString>,
    caret: LinkedSignal<usize>,
    pub(crate) editing: Signal<bool>,
    closed: Signal<Option<SharedString>>,
    pick: Signal<usize>,
    field: ElementRef,
    frame: ElementRef,
    width: Signal<f32>,
}

impl Suggesting {
    /// Follows `value`, the caret at its end.
    pub(crate) fn new(value: Prop<SharedString>) -> Self {
        Self {
            typed: linked_signal(move || value.get()),
            caret: linked_signal(move || value.with(|v| v.encode_utf16().count())),
            editing: signal(false),
            closed: signal(None),
            pick: signal(0),
            field: element_ref(),
            frame: element_ref(),
            width: signal(0.0),
        }
    }

    /// The characters before the caret.
    pub(crate) fn before(self) -> Vec<char> {
        let mut left = self.caret.get();
        self.typed.with(|t| {
            let fits = |c: &char| {
                let fits = left >= c.len_utf16();
                left = left.saturating_sub(c.len_utf16());
                fits
            };
            t.chars().take_while(fits).collect()
        })
    }

    /// The query `mark` opens before the caret, as [`trigger`] gives it, until the list is closed on it.
    pub(crate) fn query(self, mark: char) -> Option<(usize, String)> {
        if self.is_closed() { None } else { trigger(&self.before(), mark) }
    }

    /// Whether the list was closed on this text.
    pub(crate) fn is_closed(self) -> bool {
        self.closed.get() == Some(self.typed.get())
    }

    /// Closes the list until the text changes.
    pub(crate) fn close(self) {
        self.closed.set(Some(self.typed.get_untracked()));
    }

    /// Puts `with` in place of the last `back` characters before the caret, which goes behind it: the new text.
    pub(crate) fn replace(self, back: usize, with: &str) -> String {
        let head = untracked(|| self.before());
        let start = head[..head.len() - back].iter().collect::<String>() + with;
        let next = start.clone() + &self.typed.get_untracked().chars().skip(head.len()).collect::<String>();
        let caret = start.encode_utf16().count();
        self.typed.set(next.clone().into());
        self.caret.set(caret);
        self.field.set_selection(caret as u32, caret as u32);
        self.pick.set(0);
        next
    }

    /// The box around the field, which the list stands at.
    pub(crate) fn frame(self, frame: View) -> View {
        let width = self.width;
        frame.element_ref(&self.frame).on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
    }

    /// The field's input: the arrows move the highlight through `count` rows, Tab and Return `take` the highlighted one, Return without rows submits.
    pub(crate) fn input(self, count: impl Fn() -> usize + Copy + 'static, take: impl Fn(usize) + Copy + 'static, changed: impl Fn(String) + Copy + 'static, submitted: impl Fn(String) + Copy + 'static) -> nsh_base::Input {
        let Self { typed, caret, editing, pick, .. } = self;
        let highlighted = move |rows: usize| pick.get_untracked().min(rows - 1);
        effect(move || {
            let rows = count();
            if rows == 0 || !editing.get() {
                return;
            }
            let keys = KeyOptions { when: When::Always, for_focus: true, repeat: true, ..KeyOptions::default() };
            on_key_with("down", keys, move |_| pick.set((highlighted(rows) + 1) % rows));
            on_key_with("up", keys, move |_| pick.set((highlighted(rows) + rows - 1) % rows));
            on_key_with("tab", KeyOptions { repeat: false, ..keys }, move |_| take(highlighted(rows)));
        });
        nsh_base::input()
            .value(move || typed.get().to_string())
            .element_ref(&self.field)
            .submit_behavior(SubmitBehavior::Submit)
            .on_focus(move || editing.set(true))
            .on_blur(move || editing.set(false))
            .on_selection_change(move |s: &Selection| caret.set(s.end as usize))
            .on_change(move |t: &str| {
                typed.set(t.to_string().into());
                pick.set(0);
                changed(t.to_string());
            })
            .on_submit(move |t: &str| match untracked(count) {
                0 => submitted(t.to_string()),
                rows => take(highlighted(rows)),
            })
    }

    /// The list over the page, at the start of the field, `above` it or below; a press outside closes it, Escape runs `cancel`.
    pub(crate) fn list(self, label: Prop<SharedString>, role: AccessibilityRole, above: bool, cancel: impl Fn() + Copy + 'static, rows: impl IntoElement) -> Overlay {
        let width = self.width;
        overlay()
            .anchor(&self.frame)
            .placement(if above { Placement::Top } else { Placement::Bottom })
            .align(Align::Start)
            .offset(space::S1)
            .margin(space::S2)
            .on_press_outside(move |_: &Point<Points>| self.close())
            .on_cancel(cancel)
            .child(
                appear(view())
                    .style_with(move |s| if above { s.origin_bottom() } else { s.origin_top() })
                    .w(move || px(if width.get() > 0.0 { width.get().min(WIDEST) } else { WIDEST }))
                    .rounded(radius::MD)
                    .border(stroke::BORDER)
                    .border_color(color::border)
                    .bg(color::popover)
                    .text_color(color::popover_foreground)
                    .shadow(shadow::MD)
                    .overflow_hidden()
                    .child(scroll().max_h(TALLEST).child(view().p(space::S1).accessible(true).role(role).label(label).child(rows))),
            )
    }

    /// Whether the row at `at` is highlighted.
    pub(crate) fn highlights(self, at: ReadSignal<usize>) -> bool {
        self.pick.get() == at.get()
    }

    /// A row of the list called `name`: a pointer highlights it, a press takes it, and it stays in view while highlighted.
    pub(crate) fn row(self, at: ReadSignal<usize>, role: AccessibilityRole, name: impl Fn() -> SharedString + 'static, take: impl Fn() + 'static) -> nsh_base::ButtonElement {
        let (hot, place) = (move || self.highlights(at), element_ref());
        effect(move || {
            if hot() {
                place.reveal(RevealOptions::default().vertical(ScrollAlignment::Nearest));
            }
        });
        state_transition(nsh_base::button())
            .element_ref(&place)
            .role(role)
            .accessibility_label(move || Some(name()))
            .selected(hot)
            .on_press(take)
            .on_mouse_enter(move |_: &MouseEvent| self.pick.set(at.get_untracked()))
            .style_with(|s| row(s, Size::Default))
            .bg(move || if hot() { color::accent() } else { AdaptiveColor::TRANSPARENT })
    }

    /// The key that takes the row at `at`, shown at its end while it is highlighted.
    pub(crate) fn key(self, at: ReadSignal<usize>) -> impl IntoElement {
        view().w(space::S4).flex_shrink_0().child(when(move || self.highlights(at), || icon().glyph(IconGlyph::Enter).variant(IconVariant::Muted).size(Size::Small)))
    }

    /// The line in place of the rows while nothing matches.
    pub(crate) fn nothing(words: impl Fn() -> SharedString + 'static) -> Text {
        typeset(text(words), text::BODY).px(space::S2).py(space::S1_5).text_color(color::muted_foreground)
    }
}

/// Where `mark` opens a query at the end of `head` (at its start or after a space, no space since): the query's length with the mark, and the query.
fn trigger(head: &[char], mark: char) -> Option<(usize, String)> {
    let at = head.iter().rposition(|c| *c == mark)?;
    let opens = at == 0 || head[at - 1].is_whitespace();
    let query = &head[at + 1..];
    (opens && !query.iter().any(|c| c.is_whitespace())).then(|| (head.len() - at, query.iter().collect()))
}

/// The characters of `name` that `query` covers, whatever the case of either.
pub(crate) fn covered(name: &str, query: &str) -> Option<Range<usize>> {
    let fold = |s: &str| s.chars().filter_map(|c| c.to_lowercase().next()).collect::<Vec<_>>();
    let (name, query) = (fold(name), fold(query));
    let last = name.len().checked_sub(query.len())?;
    (0..=last).find(|&i| name[i..i + query.len()] == query[..]).map(|i| i..i + query.len())
}

/// The first letters of the first two words of `name`.
fn initials(name: &str) -> String {
    name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect()
}

/// The list opens as @ is typed after a space, narrows with every letter and puts the chosen name in the text.
#[component]
pub fn MentionInput(props: MentionInputProps, cx: Scope<MentionInputEvent>) -> impl IntoElement {
    let composer = move || props.variant.get() == MentionInputVariant::Composer;
    let word = move |at: usize| props.labels.with(|l| l.get(at).filter(|w| says(w)).cloned().unwrap_or_default());
    let person = move |i: usize| props.people.with(|p| p.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let line = Suggesting::new(props.value);
    let query = computed(move || line.query('@'));
    let matches = computed(move || {
        let Some((_, q)) = query.get() else { return vec![] };
        let mut found: Vec<(usize, usize)> = props.people.with(|p| p.iter().enumerate().filter(|(_, name)| says(name)).filter_map(|(i, name)| covered(name, &q).map(|at| (at.start.min(1), i))).collect());
        found.sort_unstable();
        found.into_iter().map(|(_, i)| i).collect::<Vec<_>>()
    });
    let mentioned = computed(move || {
        let said = line.typed.get();
        props.people.with(|p| p.iter().enumerate().filter(|(_, name)| says(name) && said.contains(&format!("@{name}"))).map(|(i, _)| i).collect::<Vec<_>>())
    });
    let insert = move |i: usize| {
        let Some((back, _)) = query.get_untracked() else { return };
        cx.emit(MentionInputEvent::Change(line.replace(back, &format!("@{} ", untracked(|| person(i))))));
        cx.emit(MentionInputEvent::Mention(i as u32));
    };
    let input = line
        .input(
            move || matches.with(Vec::len),
            move |at| insert(matches.with_untracked(|m| m[at])),
            move |t| cx.emit(MentionInputEvent::Change(t)),
            move |t| cx.emit(MentionInputEvent::Submit(t)),
        )
        .label(props.label)
        .placeholder(move || props.placeholder.get().to_string())
        .multiline(composer);
    let option = move |i: ReadSignal<usize>, at: ReadSignal<usize>| {
        let name = move || person(i.get());
        let role = move || props.roles.with(|r| r.get(i.get()).cloned().unwrap_or_default());
        let part = move |of: fn(Range<usize>, usize) -> Range<usize>| {
            move || {
                let (name, q) = (name(), query.get().map(|q| q.1).unwrap_or_default());
                let range = of(covered(&name, &q).unwrap_or(0..0), name.chars().count());
                name.chars().skip(range.start).take(range.len()).collect::<String>()
            }
        };
        line.row(at, AccessibilityRole::Option, name, move || insert(i.get_untracked()))
            .child(
                typeset(text(move || initials(&name())), TypeStyle { weight: text::LABEL.weight, ..text::CAPTION })
                    .size(space::S6)
                    .line_height(space::S6)
                    .flex_shrink_0()
                    .text_center()
                    .rounded(radius::FULL)
                    .bg(move || if line.highlights(at) { color::background() } else { color::muted() }),
            )
            .child(
                typeset(text(""), text::BODY)
                    .number_of_lines(1)
                    .flex_shrink(1.0)
                    .child(text(part(|hit, _| 0..hit.start)))
                    .child(text(part(|hit, _| hit)).font_weight(FontWeight(text::TITLE.weight)))
                    .child(text(part(|hit, end| hit.end..end))),
            )
            .child(view().flex_grow(1.0).flex_shrink(1.0).child(named(role, move || typeset(text(role), text::CAPTION).number_of_lines(1).text_right().text_color(color::muted_foreground))))
            .child(line.key(at))
    };
    let open = computed(move || query.with(Option::is_some) && !(matches.with(Vec::is_empty) && word(0).is_empty()));
    let list = move || {
        let rows = view()
            .child(each(move || matches.get(), |i: &usize| *i, option))
            .child(when(move || matches.with(Vec::is_empty), move || Suggesting::nothing(move || word(0))));
        line.list(props.label, AccessibilityRole::Listbox, untracked(composer), move || line.close(), rows)
    };
    let tall = move || if composer() { text::INPUT.line_height * 3.0 + space::S2 * 2.0 } else { touch_height(field_height(Size::Default)) };
    let under = move || {
        if mentioned.with(Vec::is_empty) {
            return named(move || word(1), move || hint_line(text(move || word(1)), Prop::from(false)));
        }
        let chip = move |i: ReadSignal<usize>, _: ReadSignal<usize>| appear(view()).child(badge().label(move || person(i.get())).variant(BadgeVariant::Secondary));
        view().flex_row().flex_wrap().gap(space::S1).child(each(move || mentioned.get(), |i: &usize| *i, chip)).into_element()
    };
    view()
        .w_full()
        .gap(space::S2)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(
            line.frame(field_box(view(), Prop::from(Size::Default), Prop::from(false), Prop::from(false)))
                .h(tall)
                .child(entry(input, Prop::from(Size::Default), Prop::from(false), Prop::from(false)).line_height(text::INPUT.line_height).py(move || if composer() { space::S2 } else { space::S0 })),
        )
        .child(view().min_h(space::S6).justify_center().child(dynamic(under)))
        .child(when(move || open.get(), list))
}
