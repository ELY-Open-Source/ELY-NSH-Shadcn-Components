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
        look::{named as shown_if, says},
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
    /// The words: pin, export, delete, the note after a deletion with `{title}`, and undo; an action or a button without one is left out.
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
/// How far left a row must be let go to be deleted.
const FAR: f32 = ACTION.0 * 3.0;

/// The side of a row its actions show on.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Side {
    Before,
    After,
}

/// A drag rests a row open or, far enough left, deletes it; on a focused row Left and Right open it, Escape closes it and Delete deletes it.
#[component]
pub fn SwipeActions(props: SwipeActionsProps, cx: Scope<SwipeActionsEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned()).unwrap_or_default();
    let named = move |i: usize| says(&word(i));
    let title = move |i: usize| props.titles.with(|t| t.get(i).cloned()).unwrap_or_default();
    let detail = move |i: usize| props.details.with(|d| d.get(i).cloned()).unwrap_or_default();
    // What a row goes by: its title, else its second line.
    let name = move |i: usize| Some(title(i)).filter(|t| says(t)).unwrap_or_else(|| detail(i));
    let rounded = move || props.variant.get() == SwipeActionsVariant::Rounded;
    // How far a row slides to show the actions on a side.
    let room = move |side: Side| {
        let actions: &[usize] = if side == Side::Before { &[PIN] } else { &[EXPORT, DELETE] };
        ACTION.0 * actions.iter().filter(|which| named(**which)).count() as f32
    };
    let (gone, pinned) = (signal(Vec::<usize>::new()), signal(Vec::<usize>::new()));
    let (open, last) = (signal(None::<(usize, Side)>), signal(None::<usize>));
    let shown = move || (0..props.titles.with(Vec::len)).filter(|i| says(&name(*i)) && !gone.with(|g| g.contains(i))).collect::<Vec<_>>();
    // How far a row travels is set as it is made: one whose actions come or go is made again.
    let rows = move || shown().into_iter().map(|i| (i, [PIN, EXPORT, DELETE].map(named))).collect::<Vec<_>>();
    let arrivals = Arrivals::new();
    // Each row's stop of the keyboard, the row the focus is in, and the one that takes it as undo brings it back.
    let (stops, within, back) = (stored(Vec::<(usize, ElementRef)>::new()), stored(None::<usize>), stored(None::<usize>));
    // The indexes kept here mean the rows of the list they were taken from.
    effect(move || {
        props.titles.with(|_| ());
        gone.set(Vec::new());
        pinned.set(Vec::new());
        open.set(None);
        last.set(None);
    });
    let remove = move |i: usize| {
        if within.get() == Some(i) {
            // The focus goes on to the row that comes up in its place, or to the one over the last.
            let rows = untracked(shown);
            let next = rows.iter().find(|n| **n > i).or_else(|| rows.iter().rfind(|n| **n < i));
            if let Some(stop) = next.and_then(|n| stops.with(|s| s.iter().find(|(at, _)| at == n).map(|(_, stop)| *stop))) {
                stop.focus();
            }
        }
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
    let row = move |at: ReadSignal<(usize, [bool; 3])>, index: ReadSignal<usize>| {
        let i = at.get_untracked().0;
        let (whole, stop) = (element_ref(), element_ref());
        stops.with(|s| s.push((i, stop)));
        cleanup(move || {
            stops.try_with(|s| s.retain(|(_, of)| *of != stop));
            // A row made again lies over its actions.
            if open.try_get().flatten().is_some_and(|(row, _)| row == i) {
                open.try_set(None);
            }
        });
        if back.get() == Some(i) {
            back.replace(None);
            request_animation_frame(move |_| stop.focus());
        }
        let x = animated_value(0.0);
        let settle = move |to: f32| spring(&x, to, motion::GENTLE);
        let side = move || open.get().filter(|(row, _)| *row == i).map(|(_, side)| side);
        effect(move || {
            if side().is_none() {
                settle(0.0);
            }
        });
        let reveal = move |to: Side| {
            let room = untracked(|| room(to));
            settle(if to == Side::Before { room } else { -room });
            open.set((room > 0.0).then_some((i, to)));
        };
        let (focused, inside) = (signal(false), signal(false));
        whole.on_focus_in(move || {
            within.replace(Some(i));
            inside.set(true);
        });
        whole.on_focus_out(move || {
            within.try_with(|w| *w = w.filter(|row| *row != i));
            inside.set(false);
        });
        // Escape closes the row from its actions too, which are covered then: the focus goes back to the row.
        effect(move || {
            if inside.get() {
                on_key_with("escape", KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| {
                    open.set(None);
                    stop.focus();
                });
            }
        });
        effect(move || {
            if !focused.get() {
                return;
            }
            let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
            on_key_with("left", keys.clone(), move |_| reveal(Side::After));
            on_key_with("right", keys.clone(), move |_| reveal(Side::Before));
            for key in ["delete", "backspace"] {
                on_key_with(key, keys.clone(), move |_| {
                    if untracked(|| named(DELETE)) {
                        remove(i);
                    }
                });
            }
        });
        let sign = move |which: usize, glyph: IconGlyph| {
            [
                icon().glyph(glyph).size(Size::Small).into_element(),
                typeset(text(move || word(which)).number_of_lines(1), TypeStyle { weight: text::LABEL.weight, ..text::CAPTION }).into_element(),
            ]
        };
        // What the row covers is out of reach of the keyboard and of screen readers as well.
        let action = move |which: usize, on: Side, glyph: IconGlyph, (fill, front): (fn() -> AdaptiveColor, fn() -> AdaptiveColor), press: Rc<dyn Fn()>| {
            nsh_base::button()
                .accessibility_label(move || Some(SharedString::from(format!("{} {}", word(which), name(i)))))
                .focusable(move || side() == Some(on))
                .on_press(move || {
                    press();
                    stop.focus();
                })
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
        let doomed = move || {
            view()
                .absolute()
                .inset(space::S0)
                .pointer_events(PointerEvents::None)
                .accessibility_elements_hidden(true)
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
                )
        };
        let actions = move |on: Side| view().flex_row().accessibility_elements_hidden(move || side() != Some(on));
        let under = view()
            .absolute()
            .inset(space::S0)
            .flex_row()
            .justify_between()
            .child(actions(Side::Before).child(when(move || named(PIN), move || action(PIN, Side::Before, IconGlyph::Pin, (color::info, color::background), Rc::new(move || pin(i))))))
            .child(
                actions(Side::After)
                    .child(when(move || named(EXPORT), move || action(EXPORT, Side::After, IconGlyph::Upload, (color::secondary, color::secondary_foreground), Rc::new(move || export(i)))))
                    .child(when(move || named(DELETE), move || action(DELETE, Side::After, IconGlyph::Trash, (color::destructive_fill, color::destructive_foreground), Rc::new(move || remove(i))))),
            )
            .child(when(move || named(DELETE), doomed));
        // A row that nothing deletes stops at the actions it has.
        let (least, most) = untracked(|| (if named(DELETE) { -FAR - ACTION.0 / 2.0 } else { -room(Side::After) }, room(Side::Before) * 1.5));
        let limits = [least, most.max(least + 1.0)];
        let face = view()
            .element_ref(&stop)
            .accessible(true).role(AccessibilityRole::Group)
            .label(move || SharedString::from(format!("{} {}", title(i), detail(i)).trim().to_string()))
            .accessibility_actions(move || {
                let offered = (0..ACTIONS.len()).filter(|at| named(*at));
                offered.map(|at| AccessibilityActionDef { name: ACTIONS[at].into(), label: Some(word(at).to_string().into()) }).collect::<Vec<_>>()
            })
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
            .on_pan_end(move |e: &PanEvent| {
                let (at, deletes) = (e.value_x.unwrap_or_default(), untracked(|| named(DELETE)));
                let (before, after) = untracked(|| (room(Side::Before), room(Side::After)));
                match at {
                    at if deletes && at < -FAR => remove(i),
                    at if at < -after / 2.0 => reveal(Side::After),
                    at if at > before / 2.0 => reveal(Side::Before),
                    _ => {
                        settle(0.0);
                        open.set(None);
                    }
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
                    .child(shown_if(move || title(i), move || typeset(text(move || title(i)).number_of_lines(1), text::LABEL).text_color(color::foreground)))
                    .child(shown_if(move || detail(i), move || typeset(text(move || detail(i)).number_of_lines(1), text::BODY).text_color(color::muted_foreground))),
            )
            .child(when(move || pinned.with(|p| p.contains(&i)), || icon().glyph(IconGlyph::Pin).variant(IconVariant::Muted).size(Size::Small)))
            .child(focus_frame());
        let row = view().element_ref(&whole).h(ROW).overflow_hidden().border_b(stroke::BORDER).border_color(color::border).child(under).child(face);
        arrivals.place(row, index)
    };
    let removed = move || SharedString::from(last.get().map(|i| word(REMOVED).replace("{title}", &name(i))).unwrap_or_default());
    let note = when(move || last.get().is_some() && (says(&removed()) || named(UNDO)), move || {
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
            .child(view().flex_1().min_w(space::S0).child(shown_if(removed, move || typeset(text(removed), text::BODY).text_color(color::popover_foreground))))
            .child(when(move || named(UNDO), move || {
                button().label(Prop::bind(move || word(UNDO))).max_w(relative(0.5)).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || {
                    if let Some(i) = last.get_untracked() {
                        back.replace(Some(i));
                        gone.update(|g| g.retain(|n| *n != i));
                        last.set(None);
                        cx.emit(SwipeActionsEvent::Undo(i as u32));
                    }
                })
            }))
    });
    view()
        .w_full()
        .max_h(relative(1.0))
        .child(scroll().flex_shrink(1.0).min_h(space::S0).child(view().role(AccessibilityRole::List).label(props.label).child(each(rows, |row: &(usize, [bool; 3])| *row, row))))
        .child(note)
}
