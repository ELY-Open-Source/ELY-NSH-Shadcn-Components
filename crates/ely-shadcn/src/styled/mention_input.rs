//! 0258 MentionInput: a message field where @ calls up the people to notify; the chosen go in as @NAME and line up under the field (reference image 3 TEXTFIELD, image 5 personnel cards).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        text::typeset,
        text_field::{caption, field_box, hint_line},
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`MentionInput`]; `field` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MentionInputVariant {
    /// One line, the people listed under it.
    #[default]
    Field,
    /// A message box of three lines, the people listed over it.
    Composer,
}

/// The props of [`MentionInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MentionInputProps {
    /// The label above the field, shown upper case; screen readers name the field by it.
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
    /// The words: no match, the hint under the field.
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

/// Where `mark` opens a query before `caret` in `text` (at the start or after a space, no space since): the mark's char index and what follows it.
pub(crate) fn trigger(text: &str, caret: usize, mark: char) -> Option<(usize, String)> {
    let head: Vec<char> = text.chars().take(caret).collect();
    let at = head.iter().rposition(|c| *c == mark)?;
    let query: String = head[at + 1..].iter().collect();
    let opens = at == 0 || head[at - 1].is_whitespace();
    (opens && !query.contains(char::is_whitespace)).then_some((at, query))
}

/// `text` with chars `from..to` replaced by `with`, and the char index after it.
pub(crate) fn splice(text: &str, from: usize, to: usize, with: &str) -> (String, usize) {
    let chars: Vec<char> = text.chars().collect();
    let out = chars[..from].iter().collect::<String>() + with + &chars[to.min(chars.len())..].iter().collect::<String>();
    (out, from + with.chars().count())
}

/// The two letters of a person's plate.
fn initials(name: &str) -> String {
    name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect()
}

/// A mention field: the list rises out of the field as @ is typed with the matched letters in vermilion, and each person mentioned drops in as a plate under the field.
#[component]
pub fn MentionInput(props: MentionInputProps, cx: Scope<MentionInputEvent>) -> impl IntoElement {
    let composer = move || props.variant.get() == MentionInputVariant::Composer;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let typed = signal(props.value.get_untracked().to_string());
    effect(move || typed.set(props.value.get().to_string()));
    let caret = signal(0usize);
    let pick = signal(0usize);
    let query = computed(move || typed.with(|t| trigger(t, caret.get(), '@')));
    let matches = computed(move || {
        let Some((_, q)) = query.get() else { return Vec::new() };
        let q = q.to_uppercase();
        let mut found: Vec<usize> = props.people.with(|p| p.iter().enumerate().filter(|(_, n)| n.to_uppercase().contains(&q)).map(|(i, _)| i).collect());
        found.sort_by_key(|&i| props.people.with(|p| !p[i].to_uppercase().starts_with(&q)));
        found
    });
    let mentioned = computed(move || typed.with(|t| props.people.with(|p| p.iter().enumerate().filter(|(_, n)| t.contains(&format!("@{n}"))).map(|(i, _)| i).collect::<Vec<_>>())));
    let field = element_ref();
    let insert = move |index: usize| {
        let (Some((at, _)), Some(name)) = (query.get_untracked(), props.people.with_untracked(|p| p.get(index).cloned())) else { return };
        let (next, to) = typed.with_untracked(|t| splice(t, at, caret.get_untracked(), &format!("@{name} ")));
        typed.set(next.clone());
        caret.set(to);
        field.set_selection(to as u32, to as u32);
        pick.set(0);
        cx.emit(MentionInputEvent::Change(next));
        cx.emit(MentionInputEvent::Mention(index as u32));
    };
    let rise = animated_value(0.0);
    effect(move || animate(&rise, if query.get().is_some() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
    let input = nsh_base::input()
        .value(typed)
        .label(props.label)
        .placeholder(move || props.placeholder.get().to_string())
        .multiline(composer)
        .element_ref(&field)
        .submit_behavior(SubmitBehavior::Submit)
        .on_selection_change(move |s: &Selection| caret.set(s.end as usize))
        .on_change(move |t: &str| {
            typed.set(t.to_string());
            pick.set(0);
            cx.emit(MentionInputEvent::Change(t.to_string()));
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
        .on_submit(move |t: &str| match matches.with_untracked(|m| m.get(pick.get_untracked()).copied()) {
            Some(i) => insert(i),
            None => cx.emit(MentionInputEvent::Submit(t.to_string())),
        })
        .flex_1()
        .min_w(space::S0)
        .h(move || if composer() { Length::from(px(text::INPUT.line_height.0 * 3.0)) } else { Length::from(touch_height(size::CONTROL)) })
        .py(move || if composer() { space::S2 } else { space::S0 })
        .font_family(text::INPUT.font)
        .text_size(text::INPUT.size)
        .line_height(text::INPUT.line_height)
        .text_color(color::card_foreground)
        .placeholder_color(move || nsh_core::prelude::color(color::muted_foreground()))
        .caret_color(move || nsh_core::prelude::color(color::ring()));
    let person = move |i: ReadSignal<usize>, at: ReadSignal<usize>| {
        let index = i.get_untracked();
        let name = move || props.people.with(|p| p.get(index).cloned().unwrap_or_default());
        let hot = move || pick.get() == at.get();
        let parts = move || {
            let full = name().to_string();
            let q = query.get().map(|q| q.1.to_uppercase()).unwrap_or_default();
            let start = full.to_uppercase().find(&q).unwrap_or(0);
            let end = (start + q.len()).min(full.len());
            (full[..start].to_string(), full[start..end].to_string(), full[end..].to_string())
        };
        state_transition(
            nsh_base::button()
                .accessibility_label(move || Some(name()))
                .on_press(move || insert(index))
                .flex_row()
                .items_center()
                .gap(space::S3)
                .min_h(touch_height(size::CONTROL_LARGE))
                .px(space::S3)
                .bg(move || if hot() { color::muted() } else { AdaptiveColor::TRANSPARENT })
                .hover(|s| s.bg(color::muted))
                .child(typeset(text(move || initials(&name())), text::LABEL).size(size::CONTROL).text_center().line_height(size::CONTROL).rounded(radius::KEY).bg(move || if hot() { color::accent() } else { color::inverse() }).text_color(move || if hot() { color::accent_foreground() } else { color::inverse_foreground() }))
                .child(
                    view()
                        .flex_1()
                        .child(
                            view()
                                .flex_row()
                                .child(typeset(text(move || parts().0), text::LABEL).text_color(color::foreground))
                                .child(typeset(text(move || parts().1), text::LABEL).text_color(color::accent))
                                .child(typeset(text(move || parts().2), text::LABEL).text_color(color::foreground)),
                        )
                        .child(typeset(text(move || props.roles.with(|r| r.get(index).cloned().unwrap_or_default())), text::BODY).text_color(color::muted_foreground)),
                ),
        )
    };
    let list = move || {
        view()
            .py(space::S1)
            .rounded(radius::MICRO)
            .border(stroke::BORDER)
            .border_color(color::foreground)
            .bg(color::popover)
            .opacity(0.0)
            .bind_opacity(&rise)
            .bind_transform(TransformKind::TranslateY, &rise.interpolate(&[0.0, 1.0], &[if composer() { space::S3.0 } else { -space::S3.0 }, 0.0]))
            .accessible(true)
            .role(AccessibilityRole::Listbox)
            .label(props.label)
            .child(each(move || matches.get(), |i: &usize| *i, person))
            .child(when(move || matches.with(Vec::is_empty), move || typeset(text(move || word(0)), text::BODY).p(space::S3).text_color(color::muted_foreground)))
    };
    let plates = each(
        move || mentioned.get(),
        |i: &usize| *i,
        move |i: ReadSignal<usize>, _: ReadSignal<usize>| {
            let drop = animated_value(if reduce_motion() { 0.0 } else { -space::S2.0 });
            animate(&drop, 0.0, motion::FAST, motion::OUT);
            let index = i.get_untracked();
            view()
                .flex_row()
                .items_center()
                .gap(space::S1)
                .pr(space::S2)
                .rounded(radius::KEY)
                .border(stroke::HAIRLINE)
                .border_color(color::foreground)
                .bind_transform(TransformKind::TranslateY, &drop)
                .child(view().w(stroke::BORDER).h(space::S5).bg(color::accent))
                .child(typeset(text(move || props.people.with(|p| p.get(index).cloned().unwrap_or_default())), text::MICRO).text_color(color::foreground))
        },
    );
    let open = move || query.get().is_some();
    view()
        .w_full()
        .gap(space::S2)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(when(move || composer() && open(), list))
        .child(field_box(view(), Prop::from(crate::Size::Default), Prop::from(false), Prop::from(false)).style_when(composer, |s| s.items_start()).child(input))
        .child(when(move || !composer() && open(), list))
        .child(view().flex_row().flex_wrap().gap(space::S1).child(plates))
        .child(when(move || !open() && mentioned.with(Vec::is_empty), move || hint_line(text(move || word(1)), Prop::from(false))))
}
