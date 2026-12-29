//! 0263 SlashMenu: a line of a document where / lists the commands; typing narrows them and Return runs the highlighted one.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_height,
    styled::{
        look::{named, row, says},
        mention_input::{Suggesting, covered},
        text::typeset,
        text_field::{caption, entry, field_box, field_height},
    },
    tokens::{color, space, text},
};

/// The look of a [`SlashMenu`]; `list` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SlashMenuVariant {
    /// The commands one under another, each with what it does across from it.
    #[default]
    List,
    /// The commands as tiles, two to a row, each with what it does under it.
    Grid,
}

/// The props of [`SlashMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SlashMenuProps {
    /// The label above the line; screen readers name the field and the menu by it.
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
    /// Shown while no command matches.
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
    /// A command was run, its `/word` taken out of the text: its index in `commands`.
    #[args(index)]
    Run(u32),
}

/// The menu opens as / is typed after a space; Escape takes the / out, a press outside closes the menu.
#[component]
pub fn SlashMenu(props: SlashMenuProps, cx: Scope<SlashMenuEvent>) -> impl IntoElement {
    let grid = move || props.variant.get() == SlashMenuVariant::Grid;
    let command = move |i: usize| props.commands.with(|c| c.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let line = Suggesting::new(props.value);
    let query = computed(move || line.query('/'));
    let matches = computed(move || {
        let Some((_, q)) = query.get() else { return vec![] };
        props.commands.with(|c| c.iter().enumerate().filter(|(_, name)| says(name) && covered(&name.replace(' ', ""), &q).is_some()).map(|(i, _)| i).collect::<Vec<_>>())
    });
    let run = move |i: usize| {
        let Some((back, _)) = query.get_untracked() else { return };
        cx.emit(SlashMenuEvent::Change(line.replace(back, "")));
        cx.emit(SlashMenuEvent::Run(i as u32));
    };
    let cancel = move || {
        if let Some((back, q)) = query.get_untracked() {
            cx.emit(SlashMenuEvent::Change(line.replace(back, &q)));
        }
    };
    let input = line
        .input(move || matches.with(Vec::len), move |at| run(matches.with_untracked(|m| m[at])), move |t| cx.emit(SlashMenuEvent::Change(t)), |_| {})
        .label(props.label)
        .placeholder(move || props.placeholder.get().to_string());
    let item = move |i: ReadSignal<usize>, at: ReadSignal<usize>| {
        let does = move || props.descriptions.with(|d| d.get(i.get()).cloned().unwrap_or_default());
        let name = typeset(text(move || command(i.get())).number_of_lines(1), text::BODY).flex_shrink(1.0);
        let does = view().flex_shrink(1.0).child(named(does, move || typeset(text(does).number_of_lines(1), text::CAPTION).style_when(move || !grid(), |s| s.text_right()).text_color(color::muted_foreground)));
        let item = line.row(at, AccessibilityRole::Menuitem, move || command(i.get()), move || run(i.get_untracked())).accessibility_hint(move || props.descriptions.with(|d| d.get(i.get()).filter(|w| says(w)).cloned()));
        if untracked(grid) {
            return item
                .style_with(|s| row(s, Size::Default).flex_col().items_stretch().justify_center().gap(space::S0).h(touch_height(space::S12)).w(relative(0.5)))
                .child(view().flex_row().items_center().child(name.flex_1()).child(line.key(at)))
                .child(does);
        }
        item.child(name).child(does.flex_grow(1.0)).child(line.key(at))
    };
    let menu = move || {
        let rows = view()
            .child(view().style_when(grid, |s| s.flex_row().flex_wrap()).child(each(move || matches.get(), |i: &usize| *i, item)))
            .child(when(move || matches.with(Vec::is_empty), move || Suggesting::nothing(move || props.empty.get())));
        line.list(props.label, AccessibilityRole::Menu, false, cancel, rows)
    };
    let open = computed(move || query.with(Option::is_some) && !(matches.with(Vec::is_empty) && !props.empty.with(|w| says(w))));
    view()
        .w_full()
        .gap(space::S2)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(
            line.frame(field_box(view(), Prop::from(Size::Default), Prop::from(false), Prop::from(false)))
                .h(touch_height(field_height(Size::Default)))
                .child(entry(input, Prop::from(Size::Default), Prop::from(false), Prop::from(false))),
        )
        .child(when(move || open.get(), menu))
}
