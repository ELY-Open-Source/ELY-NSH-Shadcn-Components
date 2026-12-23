//! 0297 PickerWheel: drum columns that snap one row at a time under a center window; rows tilt and fade with their distance from it, and the window flashes as a column comes to rest (reference image 6 drum counters, image 4 LCD window).

use nsh_core::{AccessibilityActionDef, TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::animate,
    styled::text::typeset,
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of a [`PickerWheel`]; `drum` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PickerWheelVariant {
    /// Rows tilt away from the window like a drum.
    #[default]
    Drum,
    /// Rows stay flat and only fade; the window takes accent brackets.
    Flat,
}

/// The props of [`PickerWheel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PickerWheelProps {
    /// What screen readers call the picker.
    pub label: Prop<SharedString>,
    /// Each column's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each column's options.
    #[prop(default)]
    pub columns: Prop<Vec<Vec<SharedString>>>,
    /// The option chosen in each column.
    #[prop(default)]
    pub values: Prop<Vec<u32>>,
    /// The row height.
    #[prop(default)]
    pub size: Prop<Size>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PickerWheelVariant>,
}

/// What a [`PickerWheel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PickerWheelEvent {
    /// A column came to rest on an option.
    #[args(column, index)]
    Change(u32, u32),
}

/// Rows shown in a column; the window is the middle one.
const SHOWN: f32 = 5.0;

/// A wheel picker: a fling glides and snaps natively; arrow keys and screen reader swipes step the focused column.
#[component]
pub fn PickerWheel(props: PickerWheelProps, cx: Scope<PickerWheelEvent>) -> impl IntoElement {
    let pitch = move || match props.size.get() {
        Size::Small => size::CONTROL_SMALL,
        Size::Default => size::CONTROL,
        Size::Large => size::CONTROL_LARGE,
    };
    let drum = move || props.variant.get() == PickerWheelVariant::Drum;
    let column = move |c: usize| {
        let options = move || props.columns.with(|o| o.get(c).cloned().unwrap_or_default());
        let count = move || props.columns.with(|o| o.get(c).map_or(0, Vec::len));
        let value = move || props.values.with(|v| v.get(c).copied().unwrap_or_default());
        let name = move || props.names.with(|n| n.get(c).cloned().unwrap_or_default());
        let at = signal(value());
        let (y, flash) = (animated_value(0.0), animated_value(0.0));
        let drums = element_ref();
        let land = move |i: u32| {
            flash.set(1.0);
            animate(&flash, 0.0, motion::SLOW, motion::OUT);
            if i != at.get_untracked() {
                at.set(i);
                cx.emit(PickerWheelEvent::Change(c as u32, i));
            }
        };
        let step = move |by: i32| {
            let last = count().saturating_sub(1) as i32;
            let i = (at.get_untracked() as i32 + by).clamp(0, last) as u32;
            drums.scroll_to_offset(px(pitch().0 * i as f32), !reduce_motion());
            land(i);
        };
        let focused = signal(false);
        effect(move || {
            if !focused.get() {
                return;
            }
            for (key, by) in [("down", 1), ("up", -1)] {
                on_key_with(key, KeyOptions { when: When::NotEditing, repeat: true, ..KeyOptions::default() }, move |_| step(by));
            }
            on_key_with("home", KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| step(-(at.get_untracked() as i32)));
            on_key_with("end", KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| step(count() as i32));
        });
        effect(move || {
            let i = value();
            if i != at.get_untracked() {
                at.set(i);
                drums.scroll_to_offset(px(pitch().0 * i as f32), !reduce_motion());
            }
        });
        let row = move |r: usize| {
            let h = pitch().0;
            let near = [h * (r as f32 - 2.0), h * r as f32, h * (r as f32 + 2.0)];
            typeset(text(options().get(r).cloned().unwrap_or_default()), text::INPUT)
                .h(pitch())
                .w_full()
                .text_center()
                .number_of_lines(1)
                .text_color(color::foreground)
                .bind_opacity(&y.interpolate(&near, &[0.25, 1.0, 0.25]))
                .bind_transform(TransformKind::RotateX, &y.interpolate(&near, &if drum() { [50.0, 0.0, -50.0] } else { [0.0, 0.0, 0.0] }))
        };
        let wheel = scroll()
            .element_ref(&drums)
            .scroll_value(&y)
            .snap_interval(pitch())
            .content_offset(point(px(0.0), px(pitch().0 * value() as f32)))
            .on_scroll_end(move |p: &Point<Points>| land((p.y.0 / pitch().0).round().max(0.0) as u32))
            .h(move || px(pitch().0 * SHOWN))
            .w_full()
            .child(dynamic(move || view().py(px(pitch().0 * 2.0)).children((0..count()).map(row)).into_element()));
        let window = view()
            .absolute()
            .left(space::S0)
            .right(space::S0)
            .top(move || px(pitch().0 * 2.0))
            .h(pitch)
            .pointer_events(PointerEvents::None)
            .border_t(stroke::HAIRLINE)
            .border_b(stroke::HAIRLINE)
            .border_l(move || if drum() { space::S0 } else { stroke::FOCUS })
            .border_r(move || if drum() { space::S0 } else { stroke::FOCUS })
            .border_color(move || if drum() { color::foreground() } else { color::accent() })
            .child(view().size_full().bg(color::accent).bind_opacity(&flash.interpolate(&[0.0, 1.0], &[0.0, 0.2])));
        view()
            .flex_1()
            .min_w(touch_height(size::CONTROL_LARGE))
            .gap(space::S1)
            .accessible(true)
            .role(AccessibilityRole::Adjustable)
            .label(name)
            .accessibility_value(move || Some(nsh_core::AccessibilityValue { min: Some(0.0), max: Some(count().saturating_sub(1) as f32), now: Some(at.get() as f32), text: options().get(at.get() as usize).map(|o| o.to_string().into()), ..Default::default() }))
            .accessibility_actions(vec![
                AccessibilityActionDef { name: "increment".into(), label: None },
                AccessibilityActionDef { name: "decrement".into(), label: None },
            ])
            .on_accessibility_action(move |a: &str| match a {
                "increment" => step(1),
                "decrement" => step(-1),
                _ => {}
            })
            .focusable(true)
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(typeset(text(name), text::MICRO).uppercase().text_center().text_color(color::muted_foreground))
            .child(view().relative().overflow_hidden().child(wheel).child(window))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .flex_row()
        .w_full()
        .gap(space::S2)
        .p(space::S3)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .child(dynamic(move || view().flex_row().w_full().gap(space::S2).children((0..props.columns.with(Vec::len)).map(column)).into_element()))
}
