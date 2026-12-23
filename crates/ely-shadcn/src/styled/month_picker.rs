//! 0204 MonthPicker: the twelve months of a year on a ruled grid, an ink carriage on the pick (reference image 9 db grid, image 4 CROSSFADER carriage).

use std::f32::consts::PI;

use chrono::Datelike;
use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconButtonVariant, Size,
    adaptive::touch_height,
    icon_button,
    motion::{animate, state_transition},
    styled::{calendar::local_now, icon::IconGlyph, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`MonthPicker`]; `month` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MonthPickerVariant {
    /// The months of one year; the keys step a year.
    #[default]
    Month,
    /// Alias 0205 YearPicker: a page of twelve years; the keys turn the page.
    Year,
}

/// The props of [`MonthPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MonthPickerProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The pick: `2026-12`, or `2026` for years; empty, this year.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The twelve month names, January first.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// What screen readers call the previous and the next keys.
    #[prop(default)]
    pub controls: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<MonthPickerVariant>,
}

/// What a [`MonthPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MonthPickerEvent {
    /// A month or a year was picked, in the shape of `value`.
    Change(String),
}

/// Cells in a row.
const COLUMNS: usize = 3;
/// Cells on a page.
const CELLS: i32 = 12;

/// `value` as a year and a month (`0` for none); empty is the current year; a malformed value is logged.
fn parse(value: &str) -> (i32, u32) {
    let now = local_now();
    let value = value.trim();
    if value.is_empty() {
        return (now.year(), 0);
    }
    let (y, m) = value.split_once('-').unwrap_or((value, ""));
    match (y.parse::<i32>(), if m.is_empty() { Ok(0) } else { m.parse::<u32>() }) {
        (Ok(y), Ok(m)) if m <= 12 => (y, m),
        _ => {
            log::error!("month picker: `{value}` is not YYYY-MM or YYYY");
            (now.year(), 0)
        }
    }
}

/// A month picker: the ink carriage slides to each pick; a page turn slides the grid in from its side.
#[component]
pub fn MonthPicker(props: MonthPickerProps, cx: Scope<MonthPickerEvent>) -> impl IntoElement {
    let years = move || props.variant.get() == MonthPickerVariant::Year;
    let chosen = signal(parse(&props.value.get_untracked()));
    effect(move || chosen.set(parse(&props.value.get())));
    let page = signal(chosen.get_untracked().0);
    effect(move || page.set(chosen.get().0));
    let first = move || if years() { page.get().div_euclid(CELLS) * CELLS } else { page.get() };
    let picked = move || {
        let (y, m) = chosen.get();
        if years() { usize::try_from(y - first()).ok().filter(|&i| i < CELLS as usize).unwrap_or(usize::MAX) } else if y == page.get() && m > 0 { m as usize - 1 } else { usize::MAX }
    };
    let width = signal(0.0_f32);
    let height = touch_height(size::CONTROL).0;
    let (x, y) = (animated_value(0.0), animated_value(0.0));
    effect(move || {
        let at = picked();
        if at != usize::MAX {
            animate(&x, (at % COLUMNS) as f32 * width.get() / COLUMNS as f32, motion::BASE, motion::OUT);
            animate(&y, (at / COLUMNS) as f32 * height, motion::BASE, motion::OUT);
        }
    });
    let slide = animated_value(0.0);
    let turn = move |step: i32| {
        page.update(|p| *p += if years() { step * CELLS } else { step });
        if !reduce_motion() {
            slide.keyframes([Keyframe::new(space::S5.0 * step as f32), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
        }
    };
    let control = move |at: usize| props.controls.with(|c| c.get(at).cloned().unwrap_or_default());
    let now = local_now();
    let cell = move |at: usize| {
        let value = move || first() + at as i32;
        let name = move || if years() { value().to_string().into() } else { props.months.with(|m| m.get(at).cloned().unwrap_or_default()) };
        let current = move || if years() { value() == now.year() } else { page.get() == now.year() && at as u32 + 1 == now.month() };
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(name()))
            .on_press(move || {
                let pick = if years() { (value(), 0) } else { (page.get(), at as u32 + 1) };
                chosen.set(pick);
                cx.emit(MonthPickerEvent::Change(if years() { pick.0.to_string() } else { format!("{:04}-{:02}", pick.0, pick.1) }));
            })
            .relative()
            .flex_1()
            .items_center()
            .justify_center()
            .h(px(height))
            .border(stroke::HAIRLINE)
            .border_color(color::border)
            .hover(|s| s.border_color(color::foreground))
            .focus_visible(|s| s.border_color(color::ring))
            .child(typeset(text(name), text::LABEL).uppercase().text_color(move || if picked() == at { color::primary_foreground() } else { color::foreground() }))
            .child(view().absolute().bottom(space::S1).w(space::S3).h(stroke::BORDER).bg(color::accent).style_when(move || !current(), |s| s.hidden()))
    };
    let grid = view()
        .relative()
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .bind_transform(TransformKind::TranslateX, &slide)
        .child(
            view()
                .absolute()
                .top(space::S0)
                .left(space::S0)
                .w(move || px(width.get() / COLUMNS as f32))
                .h(px(height))
                .bg(color::primary)
                .bind_transform(TransformKind::TranslateX, &x)
                .bind_transform(TransformKind::TranslateY, &y)
                .style_when(move || picked() == usize::MAX, |s| s.hidden()),
        )
        .children((0..CELLS as usize / COLUMNS).map(move |row| view().flex_row().children((0..COLUMNS).map(move |c| cell(row * COLUMNS + c)))));
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .gap(space::S2)
        .p(space::S3)
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(view().rotate(Radians(PI)).child(icon_button().glyph(IconGlyph::ArrowRight).label(Prop::bind(move || control(0))).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || turn(-1))))
                .child(typeset(text(move || if years() { format!("{} – {}", first(), first() + CELLS - 1) } else { page.get().to_string() }), text::TITLE).flex_1().text_center().text_color(color::foreground))
                .child(icon_button().glyph(IconGlyph::ArrowRight).label(Prop::bind(move || control(1))).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || turn(1))),
        )
        .child(view().overflow_hidden().child(grid))
}
