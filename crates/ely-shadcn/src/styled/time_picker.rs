//! 0202 TimePicker: a time of day in keycap segments, stepped by the arrows or typed (reference image 2 KEYCAP, image 7 14:32:00).

use chrono::NaiveTime;
use nsh_base::{HourCycle, TimeFieldSegmentEntry, TimeOfDay, TimePrecision};
use nsh_core::{TransformKind, element::StyleRefinement, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::text_field::{caption, entry_type, field_height},
    tokens::{color, motion, radius, space, stroke},
};

/// The look of a [`TimePicker`]; `box` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TimePickerVariant {
    /// 24-hour keycaps.
    #[default]
    Box,
    /// 12-hour keycaps and an AM / PM key.
    Period,
}

/// The props of [`TimePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimePickerProps {
    /// The label above the keys, shown upper case; screen readers name the field by it.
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
    /// The look.
    #[prop(default)]
    pub variant: Prop<TimePickerVariant>,
    /// The key height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No editing; drawn gray.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`TimePicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimePickerEvent {
    /// The time changed, in the shape of `value`.
    Change(String),
}

/// Theme colors of a segment: the one being edited in ink, gray while disabled.
pub(crate) const SEGMENT: &str = "text-foreground focus:bg-primary focus:text-primary-foreground focus:border-foreground disabled:text-muted-foreground";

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

/// A segment key at `size`: a hairline keycap, its colors fading over `FAST` (R4).
pub(crate) fn segment(style: StyleRefinement, size: Size) -> StyleRefinement {
    let entry = entry_type(size);
    state_transition(style)
        .items_center()
        .justify_center()
        .min_w(field_height(size))
        .h(touch_height(field_height(size)))
        .px(space::S1)
        .rounded(radius::SM)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(color::card)
        .font_family(entry.font)
        .text_size(entry.size)
}

/// A segment's digits, rolling down into place each time they change (R4).
pub(crate) fn digits(e: &TimeFieldSegmentEntry) -> impl IntoElement + use<> {
    let roll = animated_value(0.0);
    if !reduce_motion() {
        roll.keyframes([Keyframe::new(-space::S2.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::FAST).easing(motion::OUT));
    }
    text(e.label.clone()).bind_transform(TransformKind::TranslateY, &roll).bind_opacity(&roll.interpolate(&[-space::S2.0, 0.0], &[0.0, 1.0]))
}

/// The `:` between the keys, muted.
pub(crate) fn separator(style: StyleRefinement) -> StyleRefinement {
    style.px(space::S1).text_color(color::muted_foreground)
}

/// A time picker: each changed digit rolls down into its key; the key being edited fills in ink.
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
        .segment_class(Some(SharedString::from(SEGMENT)))
        .segment_style(move |s| segment(s, size.get()))
        .separator_style(separator)
        .render_segment(digits)
        .on_change(move |t: &TimeOfDay| {
            let format = if precision() == TimePrecision::Second { "%H:%M:%S" } else { "%H:%M" };
            cx.emit(TimePickerEvent::Change(t.0.format(format).to_string()));
        })
        .flex_row()
        .items_center()
        .self_start();
    view().gap(space::S1).child(caption(text(props.label).number_of_lines(1))).child(field)
}
