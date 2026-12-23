//! 0263 SlashMenu: a writing line where / opens the block commands; typing narrows them, Return runs the lit one and takes the /word out (reference image 9 db.query console, image 10 key rows).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconGlyph, Size, icon,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        mention_input::{splice, trigger},
        text::typeset,
        text_field::{caption, field_box},
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`SlashMenu`]; `list` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SlashMenuVariant {
    /// The commands one under another, numbered.
    #[default]
    List,
    /// The commands as tiles, two to a row.
    Grid,
}

/// The props of [`SlashMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SlashMenuProps {
    /// The label above the line, shown upper case; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The text; the line keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Shown while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The commands.
    #[prop(default)]
    pub commands: Prop<Vec<SharedString>>,
    /// What each command does, in the order of `commands`.
    #[prop(default)]
    pub descriptions: Prop<Vec<SharedString>>,
    /// Shown when no command matches.
    #[prop(default)]
    pub empty: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SlashMenuVariant>,
}

/// What a [`SlashMenu`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SlashMenuEvent {
    /// The text changed: the new text.
    Change(String),
    /// A command was run: its index in `commands`.
    #[args(index)]
    Run(u32),
}

/// A slash command menu: the panel unfolds from its top edge, the lit command carries a Return key cap, and a run command flashes before the panel folds.
#[component]
pub fn SlashMenu(props: SlashMenuProps, cx: Scope<SlashMenuEvent>) -> impl IntoElement {
    let grid = move || props.variant.get() == SlashMenuVariant::Grid;
    let typed = signal(props.value.get_untracked().to_string());
    effect(move || typed.set(props.value.get().to_string()));
    let (caret, pick) = (signal(0usize), signal(0usize));
    let query = computed(move || typed.with(|t| trigger(t, caret.get(), '/')));
    let matches = computed(move || {
        let Some((_, q)) = query.get() else { return Vec::new() };
        let q = q.to_uppercase();
        props.commands.with(|c| c.iter().enumerate().filter(|(_, name)| name.to_uppercase().replace(' ', "").contains(&q)).map(|(i, _)| i).collect::<Vec<_>>())
    });
    let field = element_ref();
    let run = move |index: usize| {
        let Some((at, _)) = query.get_untracked() else { return };
        let (next, to) = typed.with_untracked(|t| splice(t, at, caret.get_untracked(), ""));
        typed.set(next.clone());
        caret.set(to);
        field.set_selection(to as u32, to as u32);
        pick.set(0);
        cx.emit(SlashMenuEvent::Change(next));
        cx.emit(SlashMenuEvent::Run(index as u32));
    };
    let unfold = animated_value(0.0);
    effect(move || animate(&unfold, if query.get().is_some() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let input = nsh_base::input()
        .value(typed)
        .label(props.label)
        .placeholder(move || props.placeholder.get().to_string())
        .element_ref(&field)
        .submit_behavior(SubmitBehavior::Submit)
        .on_selection_change(move |s: &Selection| caret.set(s.end as usize))
        .on_change(move |t: &str| {
            typed.set(t.to_string());
            pick.set(0);
            cx.emit(SlashMenuEvent::Change(t.to_string()));
        })
        .on_key_press(move |key: &str| {
            let count = matches.with_untracked(Vec::len);
            match key {
                "ArrowDown" if count > 0 => pick.update(|p| *p = (*p + 1) % count),
                "ArrowUp" if count > 0 => pick.update(|p| *p = (*p + count - 1) % count),
                "Escape" => {
                    if let Some((at, _)) = query.get_untracked() {
                        let (next, to) = typed.with_untracked(|t| splice(t, at, at + 1, ""));
                        typed.set(next);
                        field.set_selection(to as u32, to as u32);
                    }
                }
                _ => {}
            }
        })
        .on_submit(move |_: &str| {
            if let Some(i) = matches.with_untracked(|m| m.get(pick.get_untracked()).copied()) {
                run(i);
            }
        })
        .flex_1()
        .min_w(space::S0)
        .h(touch_height(size::CONTROL))
        .font_family(text::INPUT.font)
        .text_size(text::INPUT.size)
        .text_color(color::card_foreground)
        .placeholder_color(move || nsh_core::prelude::color(color::muted_foreground()))
        .caret_color(move || nsh_core::prelude::color(color::ring()));
    let command = move |i: ReadSignal<usize>, at: ReadSignal<usize>| {
        let index = i.get_untracked();
        let hot = move || pick.get() == at.get();
        state_transition(
            nsh_base::button()
                .accessibility_label(move || props.commands.with(|c| c.get(index).cloned()))
                .accessibility_hint(move || props.descriptions.with(|d| d.get(index).cloned()))
                .on_press(move || run(index))
                .flex_row()
                .items_center()
                .gap(space::S3)
                .min_h(touch_height(size::CONTROL_LARGE))
                .px(space::S3)
                .py(space::S1)
                .style_when(grid, |s| s.basis(relative(0.5)).border_b(stroke::HAIRLINE).border_r(stroke::HAIRLINE).border_color(color::border))
                .bg(move || if hot() { color::inverse() } else { AdaptiveColor::TRANSPARENT })
                .hover(|s| s.bg(color::muted))
                .child(typeset(text(format!("{:02}", index + 1)), text::MICRO).w(space::S5).text_color(move || if hot() { color::inverse_accent() } else { color::muted_foreground() }))
                .child(
                    view()
                        .flex_1()
                        .min_w(space::S0)
                        .child(typeset(text(move || props.commands.with(|c| c.get(index).cloned().unwrap_or_default())), text::LABEL).text_color(move || if hot() { color::inverse_foreground() } else { color::foreground() }))
                        .child(typeset(text(move || props.descriptions.with(|d| d.get(index).cloned().unwrap_or_default())), text::BODY).number_of_lines(1).text_color(move || if hot() { color::inverse_line() } else { color::muted_foreground() })),
                )
                .child(view().px(space::S1).rounded(radius::KEY).border(stroke::HAIRLINE).border_color(color::inverse_line).text_color(color::inverse_foreground).style_when(move || !hot(), |s| s.hidden()).child(icon().glyph(IconGlyph::Enter).size(Size::Small))),
        )
    };
    let menu = move || {
        view()
            .rounded(radius::MICRO)
            .border(stroke::BORDER)
            .border_color(color::foreground)
            .bg(color::popover)
            .overflow_hidden()
            .origin_top()
            .bind_transform(TransformKind::ScaleY, &unfold)
            .accessible(true)
            .role(AccessibilityRole::Menu)
            .label(props.label)
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px(space::S3)
                    .h(space::S6)
                    .border_b(stroke::BORDER)
                    .border_color(color::foreground)
                    .child(typeset(text(move || format!("/{}", query.get().map(|q| q.1).unwrap_or_default())), text::LABEL).text_color(color::accent))
                    .child(typeset(text(move || format!("{:02}", matches.with(Vec::len))), text::MICRO).text_color(color::muted_foreground)),
            )
            .child(view().style_when(grid, |s| s.flex_row().flex_wrap()).child(each(move || matches.get(), |i: &usize| *i, command)))
            .child(when(move || matches.with(Vec::is_empty), move || typeset(text(props.empty), text::BODY).p(space::S3).text_color(color::muted_foreground)))
    };
    view()
        .w_full()
        .gap(space::S2)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(field_box(view(), Prop::from(Size::Default), Prop::from(false), Prop::from(false)).child(typeset(text("/"), text::LABEL).text_color(move || if query.get().is_some() { color::accent() } else { color::muted_foreground() })).child(input))
        .child(when(move || query.get().is_some(), menu))
}
