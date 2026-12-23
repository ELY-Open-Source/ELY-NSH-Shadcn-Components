//! 0209 TimezonePicker: a time zone chosen from a list, each row with its UTC offset and its live clock (reference image 3 DROPDOWN, image 7 14:32:00).

use std::time::Duration;

use nsh_base::{SelectEntry, SelectItem, SelectValue};
use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::state_transition,
    styled::{
        icon::{IconGlyph, IconVariant, icon, side},
        look::{popup, popup_away, row, row_states, turn},
        text::typeset,
        text_field::{caption, entry_type, field_box, field_height},
    },
    tokens::{TypeStyle, color, motion, radius, space, stroke, text},
};

/// The look of a [`TimezonePicker`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TimezonePickerVariant {
    /// The field box with the zone's clock at its end.
    #[default]
    Outline,
    /// A hairline under the zone only.
    Quiet,
}

/// The props of [`TimezonePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimezonePickerProps {
    /// The label above the box, shown upper case; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// Each zone: its name and its offset from UTC, `+09:00`.
    #[prop(default)]
    pub zones: Prop<Vec<Vec<SharedString>>>,
    /// The chosen zone's name.
    #[prop(default)]
    pub value: Prop<Option<SharedString>>,
    /// Shown while nothing is chosen.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// What screen readers call the clear key; empty, no clear key.
    #[prop(default)]
    pub clear: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TimezonePickerVariant>,
    /// The box height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No opening; drawn gray with a dashed border.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`TimezonePicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimezonePickerEvent {
    /// The chosen zone's name; empty once cleared.
    Change(String),
}

/// Minutes east of UTC in `+09:00` or `-03:30`; a malformed offset is logged as zero.
fn minutes(offset: &str) -> i64 {
    let offset = offset.trim();
    let (sign, rest) = match offset.chars().next() {
        Some('-') => (-1, &offset[1..]),
        Some('+') => (1, &offset[1..]),
        _ => (1, offset),
    };
    let parsed = rest.split_once(':').and_then(|(h, m)| Some(h.parse::<i64>().ok()? * 60 + m.parse::<i64>().ok()?));
    parsed.map(|m| sign * m).unwrap_or_else(|| {
        log::error!("timezone picker: `{offset}` is not an offset like +09:00");
        0
    })
}

/// The wall clock `HH:MM:SS` at `offset` for the moment `ms`.
fn clock(ms: f64, offset: &str) -> String {
    let seconds = (ms / 1000.0).floor() as i64 + minutes(offset) * 60;
    let day = seconds.rem_euclid(86_400);
    format!("{:02}:{:02}:{:02}", day / 3600, day % 3600 / 60, day % 60)
}

/// A time zone picker: every clock ticks live; the box's clock rolls in when the zone changes.
#[component]
pub fn TimezonePicker(props: TimezonePickerProps, cx: Scope<TimezonePickerEvent>) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let open = signal(false);
    let now = signal(nsh_core::time::unix_ms());
    set_interval(Duration::from_millis(motion::TICK as u64), move || now.set(nsh_core::time::unix_ms()));
    let offset = move |name: &str| props.zones.with(|z| z.iter().find(|z| z.first().is_some_and(|n| n == name)).and_then(|z| z.get(1).cloned()).unwrap_or_default());
    let items = move || props.zones.with(|z| z.iter().filter_map(|z| z.first()).map(|n| SelectItem::new(n.clone(), n.clone())).collect::<Vec<_>>());
    let roll = animated_value(0.0);
    effect(move || {
        chosen.with(|_| ());
        if !reduce_motion() {
            roll.keyframes([Keyframe::new(-space::S2.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
        }
    });
    let cleanable = move || !props.clear.with(|c| c.is_empty());
    let readout = move |name: SharedString, style: TypeStyle| {
        let zone = name.clone();
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .child(typeset(text(move || offset(&zone)), text::CAPTION).px(space::S1).rounded(radius::SM).border(stroke::BORDER).border_color(color::border).text_color(color::muted_foreground))
            .child(typeset(text(move || clock(now.get(), &offset(&name))), style).text_color(color::muted_foreground))
    };
    let list = dynamic(move || {
        let at = size.get();
        let quiet = variant.get() == TimezonePickerVariant::Quiet;
        let entry = entry_type(at);
        let trigger = field_box(view(), size, Prop::from(false), props.disabled)
            .h(touch_height(field_height(at)))
            .when(quiet, |v| v.rounded(radius::NONE).border(space::S0).border_b(stroke::BORDER).border_color(color::border).bg(color::popover))
            .child(
                text(move || chosen.get().unwrap_or_else(|| props.placeholder.get()))
                    .number_of_lines(1)
                    .flex_grow(1.0)
                    .flex_shrink(1.0)
                    .font_family(entry.font)
                    .text_size(entry.size)
                    .text_color(move || if chosen.with(Option::is_some) { color::card_foreground() } else { color::muted_foreground() }),
            )
            .child(dynamic(move || chosen.get().map(|name| readout(name, entry).bind_transform(TransformKind::TranslateY, &roll).bind_opacity(&roll.interpolate(&[-space::S2.0, 0.0], &[0.0, 1.0])))))
            .child(dynamic(move || (cleanable() && chosen.with(Option::is_some)).then(|| view().w(space::S6))))
            .child(turn(view(), open).child(icon().glyph(IconGlyph::ChevronDown).variant(IconVariant::Muted).size(Size::Small)));
        let glyph = side(Size::Small);
        nsh_base::select()
            .relative()
            .items(items)
            .value(move || SelectValue::Controlled(chosen.get()))
            .disabled(props.disabled)
            .accessibility_label(move || Some(props.label.get()))
            .cleanable(cleanable)
            .clear_button_accessibility_label(move || Some(props.clear.get()))
            .clear_button(icon().glyph(IconGlyph::Close).variant(IconVariant::Muted).size(Size::Small))
            .clear_button_style(|s| s.absolute().top(space::S0).bottom(space::S0).right(space::S8).items_center().justify_center())
            .clear_button_class("hover:text-foreground")
            .offset(space::S1)
            .popup_style(popup)
            .popup_starting_style(popup_away)
            .popup_ending_style(popup_away)
            .backdrop_style(|s| s.bg(color::background).opacity(0.6))
            .item_class(Some(row_states()))
            .item_style(move |s| row(s, at))
            .render_item(move |e: &SelectEntry| view().flex_row().items_center().flex_1().gap(space::S2).child(text(e.title.clone()).number_of_lines(1).flex_1()).child(readout(e.value.clone(), text::CAPTION)))
            .trigger(state_transition(trigger.hit_slop(touch_slop(nsh_core::Size::new(glyph, glyph)))))
            .on_open_change(move |e: &nsh_base::SelectEvent| {
                if let nsh_base::SelectEvent::OpenChange(next, _) = e {
                    open.set(*next);
                }
            })
            .on_change(move |value: &Option<SharedString>| {
                chosen.set(value.clone());
                cx.emit(TimezonePickerEvent::Change(value.as_deref().unwrap_or_default().to_string()));
            })
    });
    view().gap(space::S1).child(caption(text(props.label).number_of_lines(1))).child(list)
}
