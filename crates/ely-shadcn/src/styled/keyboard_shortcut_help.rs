//! 0291 KeyboardShortcutHelp: the app's shortcuts grouped, filtered as you type, and lit when you press one (reference image 2 keycaps, image 6 shortcut hints).

use std::time::Duration;

use nsh_core::prelude::*;

use crate::{
    IconGlyph, KbdVariant, Size, dialog, icon, kbd,
    adaptive::touch_height,
    motion::state_transition,
    styled::{text::typeset, text_field::field_box},
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of a [`KeyboardShortcutHelp`]; `sheet` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KeyboardShortcutHelpVariant {
    /// A modal panel over the hatched backdrop while `open`.
    #[default]
    Sheet,
    /// An inline framed card, always shown.
    Card,
}

/// The props of [`KeyboardShortcutHelp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KeyboardShortcutHelpProps {
    /// The group headings.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// The group of each action.
    #[prop(default)]
    pub members: Prop<Vec<u32>>,
    /// What each shortcut does.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// Each shortcut's keys joined by `+`, as `CTRL+S`.
    #[prop(default)]
    pub keys: Prop<Vec<SharedString>>,
    /// The words: title, filter placeholder, no match for {query}, close.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Shown while true (the sheet).
    #[prop(default)]
    pub open: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<KeyboardShortcutHelpVariant>,
}

/// What a [`KeyboardShortcutHelp`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KeyboardShortcutHelpEvent {
    /// Escape, the close key or the backdrop asked it to close.
    Close,
}

/// Whether `combo` (`CTRL+SHIFT+C`) is the press `e`, holding a modifier.
fn matches(combo: &str, e: &KeyEvent) -> bool {
    let parts: Vec<String> = combo.split('+').map(|p| p.trim().to_uppercase()).collect();
    let has = |m: &str| parts.iter().any(|p| p == m);
    let ctrl = has("CTRL") || has("CMD");
    let held = e.modifiers.ctrl || e.modifiers.cmd;
    let Some(last) = parts.last() else { return false };
    let key = match e.key.as_str() {
        " " => "SPACE".to_string(),
        k => k.to_uppercase(),
    };
    (ctrl || has("ALT")) && ctrl == held && has("SHIFT") == e.modifiers.shift && has("ALT") == e.modifiers.alt && *last == key
}

/// Shortcut help: the filter narrows the rows and names the query when none match, and pressing a listed shortcut turns its keys to ink for a moment.
#[component]
pub fn KeyboardShortcutHelp(props: KeyboardShortcutHelpProps, cx: Scope<KeyboardShortcutHelpEvent>) -> impl IntoElement {
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let card = move || props.variant.get() == KeyboardShortcutHelpVariant::Card;
    let query = signal(String::new());
    let lit = signal(None::<usize>);
    let hit = move |i: usize| {
        let action = props.actions.with(|a| a.get(i).map(|s| s.to_lowercase()).unwrap_or_default());
        let keys = props.keys.with(|k| k.get(i).map(|s| s.to_lowercase()).unwrap_or_default());
        query.with(|q| {
            let q = q.trim().to_lowercase();
            q.is_empty() || action.contains(&q) || keys.contains(&q)
        })
    };
    let press = move |e: &KeyEvent| {
        let found = props.keys.with(|k| k.iter().position(|c| matches(c, e)));
        if let Some(i) = found {
            lit.set(Some(i));
            set_timeout(Duration::from_millis(motion::HOLD as u64), move || {
                if lit.get_untracked() == Some(i) {
                    lit.set(None);
                }
            });
        }
    };
    let row = move |i: usize| {
        let on = move || lit.get() == Some(i);
        view()
            .px(space::S3)
            .py(space::S1)
            .border_l(stroke::BORDER)
            .border_color(move || if on() { color::accent() } else { AdaptiveColor::TRANSPARENT })
            .child(
                kbd()
                    .keys(move || props.keys.with(|k| k.get(i).map(|c| c.split('+').map(|p| SharedString::from(p.trim().to_string())).collect::<Vec<_>>()).unwrap_or_default()))
                    .action(move || props.actions.with(|a| a.get(i).cloned().unwrap_or_default()))
                    .variant(move || if on() { KbdVariant::Ink } else { KbdVariant::Outline }),
            )
    };
    let group = move |g: usize| {
        let rows = move || (0..props.actions.with(Vec::len)).filter(|i| props.members.with(|m| m.get(*i).copied() == Some(g as u32)) && hit(*i)).collect::<Vec<_>>();
        when(
            move || !rows().is_empty(),
            move || {
                view()
                    .accessible(true)
                    .role(AccessibilityRole::Group)
                    .label(move || props.groups.with(|h| h.get(g).cloned().unwrap_or_default()))
                    .gap(space::S1)
                    .child(typeset(text(move || props.groups.with(|h| h.get(g).cloned().unwrap_or_default())), text::MICRO).uppercase().px(space::S3).pt(space::S2).text_color(color::muted_foreground))
                    .child(dynamic(move || view().gap(space::S1).children(rows().into_iter().map(row)).into_element()))
            },
        )
    };
    let body = move || {
        let none = move || (0..props.actions.with(Vec::len)).all(|i| !hit(i));
        view()
            .gap(space::S2)
            .on_key_down(press)
            .child(
                field_box(view(), Prop::from(Size::Default), Prop::from(false), Prop::from(false))
                    .h(touch_height(size::CONTROL))
                    .child(icon().glyph(IconGlyph::Search).size(Size::Small))
                    .child(
                        nsh_base::input()
                            .value(query)
                            .label(move || word(1).to_string())
                            .placeholder(move || word(1).to_string())
                            .on_change(move |t: &str| query.set(t.to_string()))
                            .flex_1()
                            .min_w(space::S0)
                            .font_family(text::BODY.font)
                            .font_weight(FontWeight(text::BODY.weight))
                            .text_size(text::BODY.size)
                            .text_color(color::card_foreground)
                            .placeholder_color(move || nsh_core::prelude::color(color::muted_foreground()))
                            .caret_color(move || nsh_core::prelude::color(color::ring())),
                    ),
            )
            .child(scroll().max_h(size::CONTROL_LARGE * 8.0).child(view().gap(space::S2).children((0..props.groups.with(Vec::len)).map(group))))
            .child(when(none, move || {
                typeset(text(move || SharedString::from(word(2).replace("{query}", &query.get()))), text::BODY).py(space::S4).text_center().text_color(color::muted_foreground)
            }))
    };
    let close = move || {
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(word(3)))
            .on_press(move || cx.emit(KeyboardShortcutHelpEvent::Close))
            .size(touch_height(size::CONTROL_SMALL))
            .items_center()
            .justify_center()
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(icon().glyph(IconGlyph::Close).size(Size::Small))
    };
    dynamic(move || {
        if card() {
            view()
                .w_full()
                .border(stroke::BORDER)
                .border_color(color::foreground)
                .bg(color::card)
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(space::S2)
                        .h(size::PANEL_HEADER)
                        .px(space::S3)
                        .border_b(stroke::BORDER)
                        .border_color(color::foreground)
                        .child(icon().glyph(IconGlyph::Keyboard).size(Size::Default))
                        .child(typeset(text(move || word(0)), text::TITLE).uppercase().flex_1().text_color(color::card_foreground).role(AccessibilityRole::Header))
                        .child(close()),
                )
                .child(body().p(space::S3))
                .into_element()
        } else {
            dialog().open(props.open).title(move || word(0)).size(Size::Large).on_close(move || cx.emit(KeyboardShortcutHelpEvent::Close)).child(body()).into_element()
        }
    })
}
