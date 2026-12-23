//! 0294 SwipeActions: rows that slide aside to show pin, export and delete, and a note that takes a deletion back.

use std::rc::Rc;

use nsh_core::{AccessibilityActionDef, LiveRegion, TransformKind, keymap::When, prelude::*};

use crate::{
    ButtonVariant, Size, button,
    motion::spring,
    styled::{
        dynamic_field_list::Arrivals,
        icon::{IconGlyph, IconVariant, icon},
        pull_to_refresh::focus_frame,
        text::typeset,
    },
    tokens::{TypeStyle, color, motion, opacity, radius, shadow, space, stroke, text},
};

/// The look of a [`SwipeActions`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SwipeActionsVariant {
    /// The actions fill the room the row leaves.
    #[default]
    Default,
    /// The actions are rounded buttons with room around them.
    Rounded,
}

/// The props of [`SwipeActions`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwipeActionsProps {
    /// What screen readers call the list.
    pub label: Prop<SharedString>,
    /// The rows' titles; a new list brings every deleted row back and unpins them all.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// The line under each title, in the same order.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The words: pin, export, delete, the note after a deletion with `{title}`, and undo.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SwipeActionsVariant>,
}

/// What a [`SwipeActions`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SwipeActionsEvent {
    /// A row was pinned or unpinned: its index in `titles`.
    #[args(index)]
    Pin(u32),
    /// A row's export button was pressed: its index.
    #[args(index)]
    Export(u32),
    /// A row was deleted: its index. The list hides it itself, so that it can come back.
    #[args(index)]
    Delete(u32),
    /// The row deleted last came back: its index.
    #[args(index)]
    Undo(u32),
}

const PIN: usize = 0;
const EXPORT: usize = 1;
const DELETE: usize = 2;
const REMOVED: usize = 3;
const UNDO: usize = 4;

/// The names screen readers know the actions by.
const ACTIONS: [&str; 3] = ["pin", "export", "delete"];

/// The height of a row.
const ROW: Points = space::S16;
/// The width of an action.
const ACTION: Points = space::S16;
/// How far a row slides to show the action before it.
const LEAD: f32 = ACTION.0;
/// How far it slides to show the two after it.
const TAIL: f32 = ACTION.0 * 2.0;
/// How far left a row must be let go to be deleted.
const FAR: f32 = ACTION.0 * 3.0;

/// A drag rests a row open or, far enough left, deletes it; on a focused row Left and Right open it, Escape closes it and Delete deletes it.
#[component]
pub fn SwipeActions(props: SwipeActionsProps, cx: Scope<SwipeActionsEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned()).unwrap_or_default();
    let title = move |i: usize| props.titles.with(|t| t.get(i).cloned()).unwrap_or_default();
    let detail = move |i: usize| props.details.with(|d| d.get(i).cloned()).unwrap_or_default();
    let rounded = move || props.variant.get() == SwipeActionsVariant::Rounded;
    let (gone, pinned) = (signal(Vec::<usize>::new()), signal(Vec::<usize>::new()));
    let (open, last) = (signal(None::<usize>), signal(None::<usize>));
    let arrivals = Arrivals::new();
    // The indexes kept here mean the rows of the list they were taken from.
    effect(move || {
        props.titles.with(|_| ());
        gone.set(Vec::new());
        pinned.set(Vec::new());
        open.set(None);
        last.set(None);
    });
    let remove = move |i: usize| {
        gone.update(|g| g.push(i));
        last.set(Some(i));
        open.set(None);
        cx.emit(SwipeActionsEvent::Delete(i as u32));
    };
    let pin = move |i: usize| {
        pinned.update(|p| match p.iter().position(|n| *n == i) {
            Some(at) => drop(p.remove(at)),
            None => p.push(i),
        });
        open.set(None);
        cx.emit(SwipeActionsEvent::Pin(i as u32));
    };
    let export = move |i: usize| {
        open.set(None);
        cx.emit(SwipeActionsEvent::Export(i as u32));
    };
    let row = move |at: ReadSignal<usize>, index: ReadSignal<usize>| {
        let i = at.get_untracked();
        let x = animated_value(0.0);
        let settle = move |to: f32| spring(&x, to, motion::GENTLE);
        effect(move || {
            if open.get() != Some(i) {
                settle(0.0);
            }
        });
        let reveal = move |to: f32| {
            settle(to);
            open.set(Some(i));
        };
        let focused = signal(false);
        effect(move || {
            if !focused.get() {
                return;
            }
            let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
            on_key_with("left", keys.clone(), move |_| reveal(-TAIL));
            on_key_with("right", keys.clone(), move |_| reveal(LEAD));
            on_key_with("escape", keys.clone(), move |_| open.set(None));
            for key in ["delete", "backspace"] {
                on_key_with(key, keys.clone(), move |_| remove(i));
            }
        });
        let sign = move |which: usize, glyph: IconGlyph| {
            [
                icon().glyph(glyph).size(Size::Small).into_element(),
                typeset(text(move || word(which)).number_of_lines(1), TypeStyle { weight: text::LABEL.weight, ..text::CAPTION }).into_element(),
            ]
        };
        let action = move |which: usize, glyph: IconGlyph, (fill, front): (fn() -> AdaptiveColor, fn() -> AdaptiveColor), press: Rc<dyn Fn()>| {
            nsh_base::button()
                .accessibility_label(move || Some(SharedString::from(format!("{} {}", word(which), title(i)))))
                .focusable(move || open.get() == Some(i))
                .on_press(move || press())
                .w(ACTION)
                .h_full()
                .style_when(rounded, |s| s.p(space::S1))
                .group()
                .child(
                    view()
                        .flex_1()
                        .items_center()
                        .justify_center()
                        .gap(space::S1)
                        .style_when(rounded, |s| s.rounded(radius::LG))
                        .bg(fill)
                        .text_color(front)
                        .group_hover(move |s| s.bg(move || fill().opacity(opacity::HOVER)))
                        .group_focus_visible(|s| s.border(stroke::LINE).border_color(color::ring))
                        .children(sign(which, glyph)),
                )
        };
        // Once letting go deletes the row, the action it does fills all the room.
        let doomed = view()
            .absolute()
            .inset(space::S0)
            .pointer_events(PointerEvents::None)
            .style_when(rounded, |s| s.p(space::S1))
            .bind_opacity(&x.interpolate(&[-FAR - 1.0, -FAR], &[1.0, 0.0]))
            .child(
                view()
                    .flex_1()
                    .items_end()
                    .style_when(rounded, |s| s.rounded(radius::LG))
                    .bg(color::destructive_fill)
                    .text_color(color::destructive_foreground)
                    .child(view().flex_1().w(move || if rounded() { ACTION - space::S1 * 2.0 } else { ACTION }).items_center().justify_center().gap(space::S1).children(sign(DELETE, IconGlyph::Trash))),
            );
        let under = view()
            .absolute()
            .inset(space::S0)
            .flex_row()
            .justify_between()
            .accessibility_elements_hidden(move || open.get() != Some(i))
            .child(action(PIN, IconGlyph::Pin, (color::info, color::background), Rc::new(move || pin(i))))
            .child(
                view()
                    .flex_row()
                    .child(action(EXPORT, IconGlyph::Upload, (color::secondary, color::secondary_foreground), Rc::new(move || export(i))))
                    .child(action(DELETE, IconGlyph::Trash, (color::destructive_fill, color::destructive_foreground), Rc::new(move || remove(i)))),
            )
            .child(doomed);
        let limits = [-FAR - LEAD / 2.0, LEAD * 1.5];
        let face = view()
            .accessible(true)
            .label(move || SharedString::from(format!("{} {}", title(i), detail(i))))
            .accessibility_actions(move || ACTIONS.iter().enumerate().map(|(at, name)| AccessibilityActionDef { name: (*name).into(), label: Some(word(at).to_string().into()) }).collect::<Vec<_>>())
            .on_accessibility_action(move |name: &str| match name {
                "pin" => pin(i),
                "export" => export(i),
                "delete" => remove(i),
                _ => {}
            })
            .focusable(true)
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .group()
            .pan_values(Some(&x), None)
            .on_pan_end(move |e: &PanEvent| match e.value_x.unwrap_or_default() {
                at if at < -FAR => remove(i),
                at if at < -TAIL / 2.0 => reveal(-TAIL),
                at if at > LEAD / 2.0 => reveal(LEAD),
                _ => {
                    settle(0.0);
                    open.set(None);
                }
            })
            .bind_transform(TransformKind::TranslateX, &x.interpolate(&limits, &limits))
            .size_full()
            .flex_row()
            .items_center()
            .gap(space::S3)
            .px(space::S4)
            .bg(color::background)
            .child(
                view()
                    .flex_1()
                    .min_w(space::S0)
                    .gap(space::S0_5)
                    .child(typeset(text(move || title(i)).number_of_lines(1), text::LABEL).text_color(color::foreground))
                    .child(typeset(text(move || detail(i)).number_of_lines(1), text::BODY).text_color(color::muted_foreground)),
            )
            .child(when(move || pinned.with(|p| p.contains(&i)), || icon().glyph(IconGlyph::Pin).variant(IconVariant::Muted).size(Size::Small)))
            .child(focus_frame());
        let row = view().h(ROW).overflow_hidden().border_b(stroke::BORDER).border_color(color::border).child(under).child(face);
        arrivals.place(row, index)
    };
    let note = when(move || last.get().is_some(), move || {
        let rise = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
        spring(&rise, 1.0, motion::GENTLE);
        view()
            .m(space::S3)
            .flex_row()
            .items_center()
            .gap(space::S3)
            .py(space::S2)
            .pl(space::S4)
            .pr(space::S2)
            .rounded(radius::LG)
            .border(stroke::BORDER)
            .border_color(color::border)
            .bg(color::popover)
            .shadow(shadow::LG)
            .accessibility_live_region(|| LiveRegion::Polite)
            .bind_opacity(&rise)
            .bind_transform(TransformKind::TranslateY, &rise.interpolate(&[0.0, 1.0], &[space::S4.0, 0.0]))
            .child(typeset(text(move || last.get().map(|i| word(REMOVED).replace("{title}", &title(i))).unwrap_or_default()), text::BODY).flex_1().text_color(color::popover_foreground))
            .child(button().label(Prop::bind(move || word(UNDO))).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || {
                if let Some(i) = last.get_untracked() {
                    gone.update(|g| g.retain(|n| *n != i));
                    last.set(None);
                    cx.emit(SwipeActionsEvent::Undo(i as u32));
                }
            }))
    });
    let shown = move || (0..props.titles.with(Vec::len)).filter(|i| !gone.with(|g| g.contains(i))).collect::<Vec<_>>();
    view()
        .w_full()
        .max_h(relative(1.0))
        .child(scroll().flex_shrink(1.0).min_h(space::S0).child(view().role(AccessibilityRole::List).label(props.label).child(each(shown, |i: &usize| *i, row))))
        .child(note)
}
