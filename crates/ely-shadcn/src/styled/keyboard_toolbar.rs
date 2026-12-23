//! 0298 KeyboardToolbar: form fields sharing a key strip over the software keyboard; previous and next step the focus, a rail mark slides to the focused field, a counter reads the place and done closes the keyboard (reference image 3 key strips, image 4 LCD counter).

use std::sync::atomic::{AtomicU32, Ordering};

use nsh_core::{TransformKind, platform::Os, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        text::typeset,
        text_field::{caption, entry, field_box},
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`KeyboardToolbar`]; `strip` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KeyboardToolbarVariant {
    /// A card strip under an ink rule.
    #[default]
    Strip,
    /// An ink strip with light keys.
    Ink,
}

/// The props of [`KeyboardToolbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KeyboardToolbarProps {
    /// What screen readers call the strip.
    pub label: Prop<SharedString>,
    /// Each field's name.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// Each field's placeholder.
    #[prop(default)]
    pub placeholders: Prop<Vec<SharedString>>,
    /// Each field's text.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The words: previous, next, done.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<KeyboardToolbarVariant>,
}

/// What a [`KeyboardToolbar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KeyboardToolbarEvent {
    /// A field's text changed.
    #[args(field, text)]
    Change(u32, SharedString),
    /// Done was pressed.
    Done,
}

/// Each instance's input accessory id.
static NEXT: AtomicU32 = AtomicU32::new(0);

/// On iOS the strip is the inputs' accessory view and rides the keyboard natively; elsewhere it sits under the fields.
#[component]
pub fn KeyboardToolbar(props: KeyboardToolbarProps, cx: Scope<KeyboardToolbarEvent>) -> impl IntoElement {
    let id = format!("ely-keyboard-toolbar-{}", NEXT.fetch_add(1, Ordering::Relaxed));
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let count = move || props.fields.with(Vec::len);
    let ink = move || props.variant.get() == KeyboardToolbarVariant::Ink;
    let fore = move || if ink() { color::inverse_foreground() } else { color::foreground() };
    let (focused, want) = (signal(None::<usize>), signal((0_usize, 0_u32)));
    let rail = animated_value(0.0);
    let pitch = text::LABEL.line_height.0 + space::S1.0 + touch_height(size::CONTROL).0 + space::S3.0;
    effect(move || {
        if let Some(i) = focused.get() {
            animate(&rail, pitch * i as f32, motion::BASE, motion::OUT);
        }
    });
    let go = move |by: i32| {
        let from = focused.get_untracked().unwrap_or_default() as i32;
        let to = (from + by).clamp(0, count().saturating_sub(1) as i32) as usize;
        want.update(|w| *w = (to, w.1 + 1));
    };
    let field = {
        let id = id.clone();
        move |i: usize| {
            let input = element_ref();
            effect(move || {
                let (to, nonce) = want.get();
                if to == i && nonce > 0 {
                    input.focus();
                }
            });
            let name = move || props.fields.with(|f| f.get(i).cloned().unwrap_or_default());
            view()
                .gap(space::S1)
                .child(caption(typeset(text(name), text::LABEL)))
                .child(
                    field_box(view(), Prop::from(Size::Default), Prop::from(false), Prop::from(false)).h(touch_height(size::CONTROL)).child(
                        entry(nsh_base::input(), Prop::from(Size::Default), Prop::from(false))
                            .element_ref(&input)
                            .input_accessory(id.clone())
                            .label(move || name().to_string())
                            .placeholder(move || props.placeholders.with(|p| p.get(i).map(|p| p.to_string()).unwrap_or_default()))
                            .value(move || props.values.with(|v| v.get(i).map(|v| v.to_string()).unwrap_or_default()))
                            .on_change(move |t: &str| cx.emit(KeyboardToolbarEvent::Change(i as u32, SharedString::from(t.to_string()))))
                            .on_focus(move || focused.set(Some(i)))
                            .on_submit(move |_: &str| go(1)),
                    ),
                )
        }
    };
    let step = move |at: usize, glyph: IconGlyph, by: i32| {
        let edge = move || focused.get().is_none_or(|f| if by < 0 { f == 0 } else { f + 1 >= count() });
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(word(at)))
            .on_press(move || go(by))
            .disabled(edge)
            .hit_slop(move || touch_slop(nsh_core::Size::new(size::CONTROL, size::CONTROL)))
            .size(size::CONTROL)
            .items_center()
            .justify_center()
            .rounded(radius::MICRO)
            .text_color(fore)
            .disabled_style(|s| s.opacity(0.3))
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(icon().glyph(glyph).size(Size::Small))
    };
    let bar = move || {
        view()
            .accessible(true)
            .role(AccessibilityRole::Toolbar)
            .label(props.label)
            .flex_row()
            .items_center()
            .gap(space::S1)
            .w_full()
            .h(touch_height(size::CONTROL_LARGE))
            .px(space::S2)
            .border_t(stroke::BORDER)
            .border_color(fore)
            .bg(move || if ink() { color::inverse() } else { color::card() })
            .child(step(0, IconGlyph::ChevronUp, -1))
            .child(step(1, IconGlyph::ChevronDown, 1))
            .child(
                typeset(text(move || focused.get().map(|f| format!("{:02} / {:02}", f + 1, count())).unwrap_or_default()), text::READOUT)
                    .flex_1()
                    .px(space::S2)
                    .text_color(fore),
            )
            .child(
                state_transition(nsh_base::button())
                    .accessibility_label(move || Some(word(2)))
                    .on_press(move || {
                        dismiss_keyboard();
                        focused.set(None);
                        cx.emit(KeyboardToolbarEvent::Done);
                    })
                    .h(size::CONTROL)
                    .px(space::S3)
                    .justify_center()
                    .rounded(radius::MICRO)
                    .bg(color::accent)
                    .text_color(color::accent_foreground)
                    .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
                    .child(typeset(text(move || word(2)), text::LABEL)),
            )
    };
    view()
        .w_full()
        .gap(space::S3)
        .child(
            view()
                .relative()
                .pl(space::S4)
                .gap(space::S3)
                .child(
                    view()
                        .absolute()
                        .left(space::S0)
                        .top(space::S0)
                        .w(space::S1)
                        .h(px(pitch - space::S3.0))
                        .bg(color::accent)
                        .style_when(move || focused.get().is_none(), |s| s.hidden())
                        .bind_transform(TransformKind::TranslateY, &rail),
                )
                .child(dynamic(move || view().gap(space::S3).children((0..count()).map(field.clone())).into_element())),
        )
        .child(bar().style_when(|| os() == Os::Ios, |s| s.hidden()))
        .child(input_accessory_view(&id).child(bar()))
}
