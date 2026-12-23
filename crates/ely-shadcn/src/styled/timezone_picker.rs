//! 0209 TimezonePicker: a time zone from a searched list, each with its offset from UTC and its clock.

use std::{rc::Rc, time::Duration};

use nsh_base::{CommandEntry, CommandItem};
use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::state_transition,
    styled::{
        combobox::Finder,
        icon::{IconGlyph, icon},
        look::says,
        text::typeset,
        text_field::caption,
    },
    tokens::{color, motion, space, text},
};

/// The look of a [`TimezonePicker`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TimezonePickerVariant {
    /// The field box under its label.
    #[default]
    Default,
    /// No label, and no box until a pointer is on it, for toolbars.
    Ghost,
}

/// The props of [`TimezonePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimezonePickerProps {
    /// The label above the box, not shown in the ghost look; screen readers name the picker by it.
    pub label: Prop<SharedString>,
    /// Each zone: its name and its offset from UTC, `+09:00`.
    #[prop(default)]
    pub zones: Prop<Vec<Vec<SharedString>>>,
    /// The chosen zone's name; the picker keeps what is chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<Option<SharedString>>,
    /// Shown while nothing is chosen.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The words, in order: what screen readers call the clear button (empty, no clear button), the search row's placeholder, the line while nothing matches.
    #[prop(default)]
    pub words: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TimezonePickerVariant>,
    /// The box height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No opening.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`TimezonePicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimezonePickerEvent {
    /// The chosen zone's name; empty once cleared.
    Change(String),
}

/// Minutes east of UTC in `+09:00` or `-03:30`, none when empty; a malformed offset is logged.
fn minutes(offset: &str) -> Option<i64> {
    let offset = offset.trim();
    if offset.is_empty() {
        return None;
    }
    let (sign, rest) = match offset.chars().next() {
        Some('-') => (-1, &offset[1..]),
        Some('+') => (1, &offset[1..]),
        _ => (1, offset),
    };
    let part = |digits: &str, below: i64| digits.parse::<i64>().ok().filter(|n| *n < below && digits.bytes().all(|b| b.is_ascii_digit()));
    let parsed = rest.split_once(':').and_then(|(h, m)| Some(part(h, 24)? * 60 + part(m, 60)?));
    if parsed.is_none() {
        log::error!("timezone picker: `{offset}` is not an offset like +09:00");
    }
    parsed.map(|m| sign * m)
}

/// The wall clock `HH:MM` at `offset`, `minute` minutes after the Unix epoch; none without a readable offset.
fn clock(minute: i64, offset: &str) -> Option<String> {
    let day = (minute + minutes(offset)?).rem_euclid(24 * 60);
    Some(format!("{:02}:{:02}", day / 60, day % 60))
}

/// The minute now, since the Unix epoch.
fn minute() -> i64 {
    (nsh_core::time::unix_ms() / 60_000.0).floor() as i64
}

/// Every clock follows the time; Delete or Backspace on the closed box clears it, as its clear button does.
#[component]
pub fn TimezonePicker(props: TimezonePickerProps, cx: Scope<TimezonePickerEvent>) -> impl IntoElement {
    let (size, disabled) = (props.size, props.disabled);
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let now = signal(minute());
    set_interval(Duration::from_millis(motion::TICK as u64), move || {
        if now.get_untracked() != minute() {
            now.set(minute());
        }
    });
    let word = move |at: usize| props.words.with(|w| w.get(at).cloned().unwrap_or_default());
    let offset = move |name: &str| props.zones.with(|z| z.iter().find(|z| z.first().is_some_and(|n| n == name)).and_then(|z| z.get(1).cloned()));
    let named = move || chosen.get().filter(|name| says(name) && props.zones.with(|z| z.iter().any(|z| z.first() == Some(name))));
    let time = move |name: SharedString| {
        let at = computed(move || offset(&name).unwrap_or_default());
        let there = computed(move || clock(now.get(), &at.get()).map(SharedString::from).unwrap_or_default());
        let figures = |words: Memo<SharedString>, tone: fn() -> AdaptiveColor| {
            when(move || !words.with(|w| w.is_empty()), move || view().text_color(tone).child(typeset(text(words), text::BODY).tabular_nums()))
        };
        view()
            .flex_row()
            .items_center()
            .gap(space::S3)
            .child(figures(at, color::muted_foreground))
            .child(figures(there, color::foreground))
    };
    let choose = move |next: Option<SharedString>| {
        if chosen.get_untracked() != next {
            chosen.set(next.clone());
            cx.emit(TimezonePickerEvent::Change(next.as_deref().unwrap_or_default().to_string()));
        }
    };
    let clearable = move || !word(0).trim().is_empty() && named().is_some() && !disabled.get();
    let open = signal(false);
    let finder = Finder {
        open,
        label: props.label,
        search: Prop::bind(move || word(1)),
        empty: Prop::bind(move || word(2)),
        items: Prop::bind(move || {
            props.zones.with(|z| z.iter().filter_map(|z| z.first().filter(|name| says(name)).map(|name| CommandItem::new(name.clone(), name.clone()).keywords(z.get(1).cloned()))).collect::<Vec<_>>())
        }),
        chosen: Prop::bind(move || named().into_iter().collect()),
        many: false,
        size,
        disabled,
        row: Rc::new(move |e: &CommandEntry| {
            view().flex_1().flex_row().items_center().gap(space::S3).child(typeset(text(e.label.clone()).number_of_lines(1), text::BODY).flex_1()).child(time(e.id.clone())).into_element()
        }),
        choose: Rc::new(move |id: &SharedString| choose(Some(id.clone()))),
        typed: Rc::new(|_: &str| {}),
        erase: Rc::new(move || {
            if clearable() {
                choose(None);
            }
        }),
    };
    let room = move || touch_height(space::S5);
    let ghost = move || props.variant.get() == TimezonePickerVariant::Ghost;
    let rest = vec![dynamic(move || named().map(time)), dynamic(move || clearable().then(|| view().w(room)))];
    let trigger = finder
        .trigger(named, props.placeholder, rest)
        .style_when(move || ghost() && !open.get(), |s| s.border_color(AdaptiveColor::TRANSPARENT).bg(AdaptiveColor::TRANSPARENT).shadow_none())
        .hover(move |s| s.style_when(ghost, |s| s.bg(color::accent)));
    let clear = move || {
        let button = nsh_base::button()
            .accessibility_label(move || Some(word(0)))
            .on_press(move || choose(None))
            .focusable(false)
            .absolute()
            .top(space::S0)
            .bottom(space::S0)
            .right(space::S8)
            .w(room)
            .items_center()
            .justify_center()
            .text_color(color::muted_foreground)
            .hover(|s| s.text_color(color::foreground))
            .child(icon().glyph(IconGlyph::Close).size(Size::Small));
        state_transition(button)
    };
    let reading = move || named().unwrap_or_else(|| props.placeholder.get());
    view()
        .gap(space::S2)
        .child(dynamic(move || (!ghost()).then(|| caption(text(props.label).number_of_lines(1)))))
        .child(view().relative().min_w(move || if clearable() { space::S8 + room() + touch_min() } else { space::S0 }).child(finder.present(trigger, reading, None)).child(dynamic(move || clearable().then(clear))))
}

#[cfg(test)]
mod tests {
    use super::clock;

    #[test]
    fn a_clock_is_the_offset_from_utc() {
        assert_eq!(clock(0, "+00:00").as_deref(), Some("00:00"));
        assert_eq!(clock(0, "+05:30").as_deref(), Some("05:30"));
        assert_eq!(clock(0, "-03:30").as_deref(), Some("20:30"));
        assert_eq!(clock(24 * 60 - 1, "+09:00").as_deref(), Some("08:59"));
    }

    #[test]
    fn without_a_readable_offset_there_is_no_clock() {
        for offset in ["", "soon", "+9", "+-9:00", "++09:00", "+09:+30", "+24:00", "+09:60", "+9223372036854775807:00", "\u{ff0b}09:00"] {
            assert_eq!(clock(0, offset), None, "{offset:?}");
        }
    }
}
