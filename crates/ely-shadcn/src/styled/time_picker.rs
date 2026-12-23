//! 0202 TimePicker: a time of day in one field box, typed or stepped a segment at a time.

use chrono::NaiveTime;
use nsh_base::{HourCycle, TimeOfDay, TimePrecision};
use nsh_core::{element::StyleRefinement, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::state_transition,
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        text_field::{caption, entry_type, field_box, field_height},
    },
    tokens::{color, opacity, radius, space, stroke},
};

/// The look of a [`TimePicker`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TimePickerVariant {
    /// The 24-hour clock.
    #[default]
    Default,
    /// The 12-hour clock, with AM or PM.
    Period,
}

/// The props of [`TimePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimePickerProps {
    /// The label above the box; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The time, `09:30`; `09:30:15` shows the seconds too.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The earliest time; empty, none.
    #[prop(default)]
    pub min: Prop<SharedString>,
    /// The latest time; empty, none.
    #[prop(default)]
    pub max: Prop<SharedString>,
    /// The clock.
    #[prop(default)]
    pub variant: Prop<TimePickerVariant>,
    /// The box height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No editing.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`TimePicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimePickerEvent {
    /// The time changed, in the shape of `value`.
    Change(String),
}

/// The classes of a segment: shaded while the keys edit it.
pub(crate) fn segment_states() -> SharedString {
    format!("text-foreground focus:bg-primary/{}", opacity::TINT * 100.0).into()
}

/// A time of day, or none when empty; a malformed one is logged.
pub(crate) fn time(text: &str) -> Option<NaiveTime> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    NaiveTime::parse_from_str(text, "%H:%M:%S")
        .or_else(|_| NaiveTime::parse_from_str(text, "%H:%M"))
        .inspect_err(|e| log::error!("time picker: `{text}` is not a time of day: {e}"))
        .ok()
}

/// A segment in a box of `size`: as tall as the text needs, or the whole box and as wide as a finger on touch screens.
pub(crate) fn segment(style: StyleRefinement, size: Size) -> StyleRefinement {
    let entry = entry_type(size);
    state_transition(style)
        .items_center()
        .justify_center()
        .min_w(touch_min())
        .h(touch_height(entry.line_height + space::S1))
        .px(space::S0_5)
        .rounded(radius::SM)
        .font_family(entry.font)
        .text_size(entry.size)
        .line_height(entry.line_height)
        .tabular_nums()
}

/// The `:` between the segments.
pub(crate) fn separator(style: StyleRefinement) -> StyleRefinement {
    style.text_color(color::muted_foreground)
}

/// The height of a box around segments: on touch screens they fill it, inside its border.
pub(crate) fn segments_height(size: Size) -> Points {
    if is_desktop() { field_height(size) } else { touch_height(field_height(size)) + stroke::BORDER * 2.0 }
}

/// Digits type into the segment being edited and go on to the next; Up and Down step it.
#[component]
pub fn TimePicker(props: TimePickerProps, cx: Scope<TimePickerEvent>) -> impl IntoElement {
    let precision = move || if props.value.with(|v| v.matches(':').count() == 2) { TimePrecision::Second } else { TimePrecision::Minute };
    let size = props.size;
    let field = nsh_base::time_field()
        .value(move || props.value.with(|v| time(v)).map(TimeOfDay))
        .min(move || props.min.with(|v| time(v)).map(TimeOfDay))
        .max(move || props.max.with(|v| time(v)).map(TimeOfDay))
        .precision(precision)
        .hour_cycle(move || if props.variant.get() == TimePickerVariant::Period { HourCycle::H12 } else { HourCycle::H23 })
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.label.get()))
        .segment_class(Some(segment_states()))
        .segment_style(move |s| segment(s, size.get()))
        .separator_style(separator)
        .on_change(move |t: &TimeOfDay| {
            let format = if precision() == TimePrecision::Second { "%H:%M:%S" } else { "%H:%M" };
            cx.emit(TimePickerEvent::Change(t.0.format(format).to_string()));
        })
        .flex_1()
        .h_full()
        .flex_row()
        .items_center();
    view().gap(space::S2).child(caption(text(props.label).number_of_lines(1))).child(
        field_box(view(), size, Prop::from(false), props.disabled)
            .h(move || segments_height(size.get()))
            .gap(space::S1_5)
            .child(icon().glyph(IconGlyph::Clock).variant(IconVariant::Muted).size(Size::Small))
            .child(field),
    )
}
