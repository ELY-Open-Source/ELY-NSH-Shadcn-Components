//! 0294 SwipeActions: rows that slide under a drag to bare a pin key at the left and export and delete keys at the right; a long drag left deletes, and the note for the deleted row offers undo (reference image 3 key strips, image 1 vermilion warning).

use nsh_core::{AccessibilityActionDef, TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        button::{ButtonVariant, button},
        icon::{IconGlyph, icon},
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`SwipeActions`]; `solid` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SwipeActionsVariant {
    /// Flush color blocks under the row.
    #[default]
    Solid,
    /// Separate rounded plates under the row.
    Plates,
}

/// The props of [`SwipeActions`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwipeActionsProps {
    /// What screen readers call the list.
    pub label: Prop<SharedString>,
    /// Each row's title.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each row's detail line.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The words: pin, export, delete, the deleted note with `{title}`, undo.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SwipeActionsVariant>,
}

/// What a [`SwipeActions`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SwipeActionsEvent {
    /// A row was pinned or unpinned.
    #[args(index)]
    Pin(u32),
    /// A row's export key was pressed.
    #[args(index)]
    Export(u32),
    /// A row was deleted.
    #[args(index)]
    Delete(u32),
    /// The last deleted row came back.
    #[args(index)]
    Undo(u32),
}

/// A swipe list: rows rest open at the keys they bare and close when another opens; arrow keys open a focused row, Delete deletes it.
#[component]
pub fn SwipeActions(props: SwipeActionsProps, cx: Scope<SwipeActionsEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let title = move |i: usize| props.titles.with(|t| t.get(i).cloned().unwrap_or_default());
    let plates = move || props.variant.get() == SwipeActionsVariant::Plates;
    let (gone, pinned) = (signal(Vec::<usize>::new()), signal(Vec::<usize>::new()));
    let (open, last) = (signal(None::<usize>), signal(None::<usize>));
    let rise = animated_value(0.0);
    let (lead, tail) = (space::S9.0, space::S9.0 * 2.0);
    let remove = move |i: usize| {
        gone.update(|g| g.push(i));
        last.set(Some(i));
        open.set(None);
        if !reduce_motion() {
            rise.keyframes([Keyframe::new(space::S5.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
        }
        cx.emit(SwipeActionsEvent::Delete(i as u32));
    };
    let row = move |i: usize| {
        let x = animated_value(0.0);
        let settle = move |to: f32| animate(&x, to, motion::BASE, motion::OUT);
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
            on_key_with("left", keys.clone(), move |_| reveal(-tail));
            on_key_with("right", keys.clone(), move |_| reveal(lead));
            on_key_with("escape", keys.clone(), move |_| open.set(None));
            for key in ["delete", "backspace"] {
                on_key_with(key, keys.clone(), move |_| remove(i));
            }
        });
        let pin = move || {
            pinned.update(|p| if let Some(at) = p.iter().position(|&n| n == i) { p.remove(at); } else { p.push(i); });
            open.set(None);
            cx.emit(SwipeActionsEvent::Pin(i as u32));
        };
        let export = move || {
            open.set(None);
            cx.emit(SwipeActionsEvent::Export(i as u32));
        };
        let key = move |at: usize, fill: fn() -> AdaptiveColor, glyph: IconGlyph, press: Box<dyn Fn()>| {
            state_transition(nsh_base::button())
                .flex_col()
                .items_center()
                .justify_center()
                .gap(space::S1)
                .accessibility_label(move || Some(SharedString::from(format!("{} {}", word(at), title(i)))))
                .on_press(move || press())
                .w(space::S9)
                .h_full()
                .m(move || if plates() { space::S1 } else { space::S0 })
                .rounded(move || if plates() { radius::MICRO } else { radius::NONE })
                .bg(fill)
                .text_color(color::inverse_foreground)
                .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
                .child(icon().glyph(glyph).size(Size::Small))
                .child(typeset(text(move || word(at)), text::MICRO))
        };
        let bin = icon().glyph(IconGlyph::Trash).size(Size::Small);
        let delete = state_transition(nsh_base::button())
            .flex_col()
            .items_center()
            .justify_center()
            .gap(space::S1)
            .accessibility_label(move || Some(SharedString::from(format!("{} {}", word(2), title(i)))))
            .on_press(move || remove(i))
            .w(space::S9)
            .h_full()
            .m(move || if plates() { space::S1 } else { space::S0 })
            .rounded(move || if plates() { radius::MICRO } else { radius::NONE })
            .bg(color::destructive)
            .text_color(color::inverse_foreground)
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(view().bind_transform(TransformKind::Scale, &x.interpolate(&[-(tail + space::S9.0), -tail], &[1.4, 1.0])).child(bin))
            .child(typeset(text(move || word(2)), text::MICRO));
        let under = view()
            .absolute()
            .top(space::S0)
            .bottom(space::S0)
            .left(space::S0)
            .right(space::S0)
            .flex_row()
            .justify_between()
            .bg(color::muted)
            .child(key(0, color::accent, IconGlyph::Pin, Box::new(pin)))
            .child(view().flex_row().h_full().child(key(1, color::inverse, IconGlyph::Upload, Box::new(export))).child(delete));
        let far = tail + space::S9.0 * 1.5;
        let face = view()
            .accessible(true)
            .label(move || SharedString::from(format!("{} {}", title(i), props.details.with(|d| d.get(i).cloned().unwrap_or_default()))))
            .accessibility_actions(move || (0..3).map(|at| AccessibilityActionDef { name: ["pin", "export", "delete"][at].into(), label: Some(word(at).to_string().into()) }).collect::<Vec<_>>())
            .on_accessibility_action(move |name: &str| match name {
                "pin" => pin(),
                "export" => export(),
                "delete" => remove(i),
                _ => {}
            })
            .focusable(true)
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .pan_values(Some(&x), None)
            .on_pan_end(move |e: &PanEvent| {
                let at = e.value_x.unwrap_or_default();
                if at < -(tail + space::S9.0) {
                    remove(i);
                } else if at < -tail * 0.5 {
                    reveal(-tail);
                } else if at > lead * 0.5 {
                    reveal(lead);
                } else {
                    settle(0.0);
                }
            })
            .bind_transform(TransformKind::TranslateX, &x.interpolate(&[-far, lead * 1.5], &[-far, lead * 1.5]))
            .size_full()
            .flex_row()
            .items_center()
            .gap(space::S3)
            .px(space::S4)
            .bg(color::card)
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(view().w(stroke::BORDER).h(space::S6).bg(move || if pinned.with(|p| p.contains(&i)) { color::accent() } else { color::border() }))
            .child(
                view()
                    .flex_1()
                    .min_w(space::S0)
                    .gap(space::S1)
                    .child(typeset(text(move || title(i)), text::LABEL).number_of_lines(1).text_color(color::card_foreground))
                    .child(typeset(text(move || props.details.with(|d| d.get(i).cloned().unwrap_or_default())), text::BODY).number_of_lines(1).text_color(color::muted_foreground)),
            )
            .child(when(move || pinned.with(|p| p.contains(&i)), || view().text_color(color::accent).child(icon().glyph(IconGlyph::Pin).size(Size::Small))));
        view()
            .relative()
            .w_full()
            .h(touch_height(size::CONTROL_LARGE + space::S5))
            .overflow_hidden()
            .border_b(stroke::HAIRLINE)
            .border_color(color::border)
            .style_when(move || gone.with(|g| g.contains(&i)), |s| s.hidden())
            .child(under)
            .child(face)
    };
    let note = view()
        .flex_row()
        .items_center()
        .gap(space::S3)
        .px(space::S4)
        .min_h(touch_height(size::CONTROL_LARGE))
        .bg(color::inverse)
        .accessible(true)
        .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
        .bind_transform(TransformKind::TranslateY, &rise)
        .style_when(move || last.get().is_none(), |s| s.hidden())
        .child(view().w(space::S1).h(space::S5).bg(color::destructive))
        .child(typeset(text(move || last.get().map(|i| word(3).replace("{title}", &title(i))).unwrap_or_default()), text::BODY).flex_1().text_color(color::inverse_foreground))
        .child(button().label(move || word(4)).variant(ButtonVariant::Accent).size(Size::Small).on_press(move || {
            if let Some(i) = last.get_untracked() {
                gone.update(|g| g.retain(|&n| n != i));
                last.set(None);
                cx.emit(SwipeActionsEvent::Undo(i as u32));
            }
        }));
    view()
        .accessible(true)
        .role(AccessibilityRole::List)
        .label(props.label)
        .w_full()
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .overflow_hidden()
        .child(dynamic(move || view().children((0..props.titles.with(Vec::len)).map(row)).into_element()))
        .child(note)
}

