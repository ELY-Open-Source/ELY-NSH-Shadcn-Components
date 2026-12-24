//! 0291 KeyboardShortcutHelp: an app's shortcuts in groups, found by typing, each lit when its keys are pressed.

use std::time::Duration;

use nsh_core::{RevealOptions, ScrollAlignment, prelude::*};

use crate::{
    IconButtonVariant, Size, dialog, icon_button, kbd,
    motion::state_transition,
    search_field,
    styled::{
        data_table::{TITLE, frame, ringed_inside},
        look::{either, named, says},
        search_field::forget,
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, text},
};

/// The look of a [`KeyboardShortcutHelp`]; `dialog` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KeyboardShortcutHelpVariant {
    /// A dialog, shown while `open`.
    #[default]
    Dialog,
    /// A bordered panel in the page, always shown.
    Card,
}

/// The props of [`KeyboardShortcutHelp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KeyboardShortcutHelpProps {
    /// The group headings.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// The group of each action, an index in `groups`.
    #[prop(default)]
    pub members: Prop<Vec<u32>>,
    /// What each shortcut does.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// Each shortcut's keys joined by `+`, as `Ctrl+Shift+K`.
    #[prop(default)]
    pub keys: Prop<Vec<SharedString>>,
    /// The words: the title, the search field's placeholder, what shows when nothing matches (`{query}` what was typed), and what screen readers call the panel's close button and the button that empties the field.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Shown while true (the dialog).
    #[prop(default)]
    pub open: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<KeyboardShortcutHelpVariant>,
}

/// What a [`KeyboardShortcutHelp`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KeyboardShortcutHelpEvent {
    /// Escape, the close button or a press outside the dialog asked it to close.
    Close,
}

/// The most of the list in view before it scrolls.
const LIST: Points = px(space::S16.0 * 5.0);

/// The keys of `combo` (`Ctrl+Shift+K`).
fn parts(combo: &str) -> impl Iterator<Item = &str> {
    let combo = combo.trim();
    // A plus at the end is the plus key.
    let (held, plus) = combo.strip_suffix('+').map_or((combo, None), |held| (held, Some("+")));
    held.split('+').map(str::trim).filter(|key| !key.is_empty()).chain(plus)
}

/// Whether `combo` is the press `e`, holding a modifier.
fn matches(combo: &str, e: &KeyEvent) -> bool {
    let has = |m: &str| parts(combo).any(|p| p.eq_ignore_ascii_case(m));
    let ctrl = has("ctrl") || has("cmd");
    let held = e.modifiers.ctrl || e.modifiers.cmd;
    let Some(last) = parts(combo).last() else { return false };
    let key = if e.key.as_str() == " " { "space" } else { e.key.as_str() };
    (ctrl || has("alt")) && ctrl == held && has("shift") == e.modifiers.shift && has("alt") == e.modifiers.alt && last.to_lowercase() == key.to_lowercase()
}

/// The search looks through the actions and their keys; a listed shortcut pressed inside lights its row for a moment.
#[component]
pub fn KeyboardShortcutHelp(props: KeyboardShortcutHelpProps, cx: Scope<KeyboardShortcutHelpEvent>) -> impl IntoElement {
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let query = signal(String::new());
    forget(query, move || word(1));
    let lit = signal(None::<usize>);
    let clearing = stored(None::<Spawned<()>>);
    let of = move |list: Prop<Vec<SharedString>>, i: usize| list.with(|l| l.get(i).cloned().unwrap_or_default());
    let count = move || props.actions.with(Vec::len);
    // The actions that show, each with its group.
    let shown = computed(move || {
        let (sought, groups) = (query.with(|q| q.trim().to_lowercase()), props.groups.with(Vec::len));
        let hit = |i: usize| says(&of(props.actions, i)) && (of(props.actions, i).to_lowercase().contains(&sought) || of(props.keys, i).to_lowercase().contains(&sought));
        let group = |i: usize| props.members.with(|m| m.get(i).map(|g| *g as usize)).filter(|g| *g < groups);
        (0..count()).filter(|i| hit(*i)).filter_map(|i| Some((i, group(i)?))).collect::<Vec<_>>()
    });
    let press = move |e: &KeyEvent| {
        if let Some(i) = shown.with_untracked(|s| s.iter().map(|(i, _)| *i).filter(|i| matches(&untracked(|| of(props.keys, *i)), e)).min()) {
            lit.set(Some(i));
            if let Some(clock) = clearing.replace(Some(set_timeout(Duration::from_millis(motion::HOLD as u64), move || lit.set(None)))) {
                clock.cancel();
            }
        }
    };
    let row = move |i: ReadSignal<usize>, _: ReadSignal<usize>| {
        let on = move || lit.get() == Some(i.get());
        let me = element_ref();
        effect(move || {
            if on() {
                me.reveal(RevealOptions::default().vertical(ScrollAlignment::Nearest));
            }
        });
        let keys = move || parts(&of(props.keys, i.get())).map(|p| SharedString::from(p.to_string())).collect::<Vec<_>>();
        state_transition(view())
            .element_ref(&me)
            .flex_row()
            .items_center()
            .justify_between()
            .gap(space::S4)
            .min_h(size::CONTROL)
            .px(space::S2)
            .py(space::S1)
            .rounded(radius::MD)
            .bg(move || if on() { color::accent() } else { AdaptiveColor::TRANSPARENT })
            .child(typeset(text(move || of(props.actions, i.get())), text::BODY).flex_shrink(1.0).text_color(color::foreground).style_when(on, |s| s.font_weight(FontWeight(text::LABEL.weight))))
            .child(kbd().keys(keys).flex_shrink(0.0))
    };
    let group = move |g: usize| {
        let rows = computed(move || shown.with(|s| s.iter().filter(|(_, of)| *of == g).map(|(i, _)| *i).collect::<Vec<_>>()));
        let heading = move || of(props.groups, g);
        view()
            .role(AccessibilityRole::Group)
            .label(heading)
            .style_when(move || rows.with(Vec::is_empty), |s| s.hidden())
            .child(named(heading, move || typeset(text(heading), TITLE).px(space::S2).py(space::S1_5).role(AccessibilityRole::Header).text_color(color::muted_foreground)))
            .child(each(rows, |i: &usize| *i, row))
    };
    let body = move || {
        let none = move || shown.with(Vec::is_empty);
        let search = move || search_field().label(move || word(1)).placeholder(move || word(1)).clear(move || word(4)).value(move || SharedString::from(query.get())).on_change(move |t: &String| query.set(t.clone()));
        let groups = view().gap(space::S3).child(dynamic(move || (0..props.groups.with(Vec::len)).map(group).collect::<Vec<_>>()));
        // Without the field the list takes the focus, so that the keys pressed come to it.
        let stop = move || !says(&word(1)) && !none();
        let list = scroll()
            .role(move || if stop() { AccessibilityRole::Group } else { AccessibilityRole::None })
            .label(move || if stop() { either(word(0), || shown.with(|s| either(of(props.groups, s[0].1), || of(props.actions, s[0].0)))) } else { SharedString::default() })
            .focusable(stop)
            .focus_visible(ringed_inside)
            .max_h(LIST)
            .mx(-space::S2);
        view()
            .gap(space::S3)
            .on_key_down(press)
            .child(named(move || word(1), search))
            .child(list.child(groups))
            .child(when(move || none() && says(&word(2)), move || typeset(text(move || word(2).replace("{query}", query.get().trim())), text::BODY).py(space::S6).text_center().text_color(color::muted_foreground)))
    };
    dynamic(move || {
        if props.variant.get() == KeyboardShortcutHelpVariant::Dialog {
            return dialog().open(props.open).title(move || word(0)).close(move || word(3)).on_close(move || cx.emit(KeyboardShortcutHelpEvent::Close)).child(body()).into_element();
        }
        let close = move || icon_button().label(move || word(3)).variant(IconButtonVariant::Close).size(Size::Small).on_press(move || cx.emit(KeyboardShortcutHelpEvent::Close));
        let title = move || typeset(text(move || word(0)), text::TITLE).role(AccessibilityRole::Header).text_color(color::card_foreground);
        let head = move || view().flex_row().items_center().gap(space::S2).child(view().flex_1().child(named(move || word(0), title))).child(named(move || word(3), close));
        frame(view()).w_full().gap(space::S4).p(space::S4).child(when(move || says(&word(0)) || says(&word(3)), head)).child(body()).into_element()
    })
}
