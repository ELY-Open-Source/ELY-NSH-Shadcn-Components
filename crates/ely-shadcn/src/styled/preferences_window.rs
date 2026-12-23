//! 0292 PreferencesWindow: the app's settings by category, a rail of categories beside switch and choice rows, with a reset (reference image 3 settings panel, image 2 PILL TOGGLE SWITCHES).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, IconGlyph, Size, button, icon, segmented_control, switch,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of a [`PreferencesWindow`]; `window` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PreferencesWindowVariant {
    /// An ink-framed window with a title strip and a close key.
    #[default]
    Window,
    /// No frame or strip, to fill a window of its own.
    Plain,
}

/// The props of [`PreferencesWindow`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PreferencesWindowProps {
    /// The words: title, reset, close.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The category names.
    #[prop(default)]
    pub categories: Prop<Vec<SharedString>>,
    /// The category of each row.
    #[prop(default)]
    pub members: Prop<Vec<u32>>,
    /// The row names.
    #[prop(default)]
    pub rows: Prop<Vec<SharedString>>,
    /// The line under each row's name.
    #[prop(default)]
    pub hints: Prop<Vec<SharedString>>,
    /// Each row's choices; a row with none is a switch.
    #[prop(default)]
    pub choices: Prop<Vec<Vec<SharedString>>>,
    /// Each row's starting value: the choice's index, or 1 for a switch that is on.
    #[prop(default)]
    pub values: Prop<Vec<u32>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PreferencesWindowVariant>,
}

/// What a [`PreferencesWindow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PreferencesWindowEvent {
    /// A row changed: its index and its value.
    #[args(row, value)]
    Change(u32, u32),
    /// Reset put every row back to its starting value.
    Reset,
    /// The close key was pressed.
    Close,
}

/// Preferences: the category rail's red marker slides to the chosen one as its rows rise in, and reset flashes the rows it puts back.
#[component]
pub fn PreferencesWindow(props: PreferencesWindowProps, cx: Scope<PreferencesWindowEvent>) -> impl IntoElement {
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let plain = move || props.variant.get() == PreferencesWindowVariant::Plain;
    let values = signal(props.values.get_untracked());
    effect(move || values.set(props.values.get()));
    let category = signal(0usize);
    let reverted = signal(Vec::<usize>::new());
    let rise = animated_value(0.0);
    let marker = animated_value(0.0);
    let rail_step = size::CONTROL_LARGE.0;
    effect(move || {
        let at = category.get();
        animate(&marker, at as f32 * rail_step, motion::BASE, motion::OUT);
        if !reduce_motion() {
            rise.keyframes([Keyframe::new(space::S3.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
        }
    });
    let value = move |r: usize| values.with(|v| v.get(r).copied().unwrap_or(0));
    let set = move |r: usize, next: u32| {
        values.update(|v| {
            if let Some(slot) = v.get_mut(r) {
                *slot = next;
            }
        });
        cx.emit(PreferencesWindowEvent::Change(r as u32, next));
    };
    let row = move |r: usize| {
        let name = move || props.rows.with(|n| n.get(r).cloned().unwrap_or_default());
        let hint = move || props.hints.with(|n| n.get(r).cloned().unwrap_or_default());
        let options = props.choices.with(|c| c.get(r).cloned().unwrap_or_default());
        let flash = animated_value(0.0);
        effect(move || {
            if reverted.with(|v| v.contains(&r)) {
                flash.set(1.0);
                animate(&flash, 0.0, motion::SLOW, motion::OUT);
            }
        });
        let control = if options.is_empty() {
            switch().label(name).hint(hint).checked(Prop::bind(move || value(r) == 1)).on_change(move |on: &bool| set(r, u32::from(*on))).into_element()
        } else {
            view()
                .gap(space::S2)
                .child(typeset(text(name), text::LABEL).uppercase().text_color(color::foreground))
                .child(typeset(text(hint), text::BODY).text_color(color::muted_foreground))
                .child(segmented_control().label(name).items(options).value(Prop::bind(move || value(r))).size(Size::Small).on_change(move |at: &u32| set(r, *at)))
                .into_element()
        };
        view()
            .py(space::S3)
            .pl(space::S3)
            .border_b(stroke::HAIRLINE)
            .border_l(stroke::BORDER)
            .border_color(color::border)
            .child(view().absolute().left(space::S0).top(space::S0).bottom(space::S0).w(stroke::BORDER).bg(color::accent).bind_opacity(&flash))
            .child(control)
    };
    let reset = move || {
        let start = props.values.get_untracked();
        reverted.set((0..start.len()).filter(|r| values.with_untracked(|v| v.get(*r) != start.get(*r))).collect());
        values.set(start);
        cx.emit(PreferencesWindowEvent::Reset);
    };
    let rail = move || {
        let count = props.categories.with(Vec::len);
        let tab = move |c: usize| {
            let here = move || category.get() == c;
            state_transition(nsh_base::button())
                .accessibility_label(move || Some(props.categories.with(|n| n.get(c).cloned().unwrap_or_default())))
                .selected(here)
                .on_press(move || category.set(c))
                .flex_row()
                .items_center()
                .justify_between()
                .gap(space::S2)
                .h(touch_height(size::CONTROL_LARGE))
                .px(space::S3)
                .hover(|s| s.bg(color::muted))
                .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
                .child(typeset(text(move || props.categories.with(|n| n.get(c).cloned().unwrap_or_default())), text::LABEL).uppercase().text_color(move || if here() { color::foreground() } else { color::muted_foreground() }))
                .child(typeset(text(SharedString::from(props.members.with(|m| m.iter().filter(|g| **g == c as u32).count()).to_string())), text::MICRO).text_color(color::muted_foreground))
        };
        if is_desktop() {
            view()
                .accessible(true)
                .role(AccessibilityRole::Tablist)
                .label(move || word(0))
                .w(space::S9 * 3.0)
                .border_r(stroke::HAIRLINE)
                .border_color(color::border)
                .child(view().absolute().left(space::S0).top(space::S0).w(stroke::BORDER).h(size::CONTROL_LARGE).bg(color::accent).bind_transform(TransformKind::TranslateY, &marker))
                .children((0..count).map(tab))
                .into_element()
        } else {
            scroll().horizontal().border_b(stroke::HAIRLINE).border_color(color::border).child(view().accessible(true).role(AccessibilityRole::Tablist).label(move || word(0)).flex_row().children((0..count).map(tab))).into_element()
        }
    };
    let page = move || {
        view()
            .accessible(true)
            .role(AccessibilityRole::TabPanel)
            .flex_1()
            .min_w(space::S0)
            .px(space::S4)
            .bind_transform(TransformKind::TranslateY, &rise)
            .child(dynamic(move || {
                let c = category.get() as u32;
                view().children((0..props.rows.with(Vec::len)).filter(move |r| props.members.with(|m| m.get(*r).copied() == Some(c))).map(row)).into_element()
            }))
            .child(view().flex_row().justify_end().py(space::S3).child(button().label(move || word(1)).variant(ButtonVariant::Quiet).on_press(reset)))
    };
    let strip = move || {
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .h(size::PANEL_HEADER)
            .px(space::S3)
            .border_b(stroke::BORDER)
            .border_color(color::foreground)
            .child(icon().glyph(IconGlyph::Settings).size(Size::Default))
            .child(typeset(text(move || word(0)), text::TITLE).uppercase().flex_1().text_color(color::card_foreground).role(AccessibilityRole::Header))
            .child(
                state_transition(nsh_base::button())
                    .accessibility_label(move || Some(word(2)))
                    .on_press(move || cx.emit(PreferencesWindowEvent::Close))
                    .size(touch_height(size::CONTROL_SMALL))
                    .items_center()
                    .justify_center()
                    .hover(|s| s.bg(color::accent).text_color(color::accent_foreground))
                    .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
                    .child(icon().glyph(IconGlyph::Close).size(Size::Small)),
            )
    };
    view()
        .w_full()
        .border(move || if plain() { space::S0 } else { stroke::BORDER })
        .border_color(color::foreground)
        .bg(color::card)
        .overflow_hidden()
        .child(when(move || !plain(), strip))
        .child(view().style_when(is_desktop, |s| s.flex_row()).child(rail()).child(page()))
}
