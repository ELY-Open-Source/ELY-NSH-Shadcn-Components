//! 0319 LcdReadout: two lines of sixteen characters, each in its cell, a page at a time, with a backlight to switch.

use nsh_core::{element::linked_signal, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_min, touch_slop},
    motion::{animate, state_transition},
    styled::{
        button::{ButtonVariant, face, height},
        icon::{IconGlyph, icon},
        look::{ringed, says},
        segment_display::{screen, tones},
        stat_card::spoken,
        text::resized,
    },
    tokens::{TypeStyle, color, motion, opacity, radius, space, stroke, text},
};

/// The look of an [`LcdReadout`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LcdReadoutVariant {
    /// Characters in the primary color on a card.
    #[default]
    Default,
    /// Light characters on a face in the primary color.
    Filled,
}

/// The props of [`LcdReadout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LcdReadoutProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The lines, two to a page, each cut at 16 characters.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// What screen readers call the backlight button; none shows no button.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The index of the page; the display keeps what was pressed until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LcdReadoutVariant>,
    /// The characters' type: 12, 18 or 24 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What an [`LcdReadout`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LcdReadoutEvent {
    /// A press or an arrow key went on to another page: its index.
    #[args(index)]
    Page(u32),
    /// The backlight was switched: whether it is on.
    #[args(on)]
    Backlight(bool),
}

/// The characters of a line, and the lines of a page.
const COLUMNS: usize = 16;
const LINES: usize = 2;

/// The type of a character at `size` and the width of its cell.
fn cell(size: Size) -> (TypeStyle, Points) {
    let mono = |scale: TypeStyle| TypeStyle { size: scale.size, line_height: scale.line_height, ..text::MONO };
    match size {
        Size::Small => (text::MONO, space::S2),
        Size::Default => (mono(text::H3), space::S3),
        Size::Large => (mono(text::STAT), space::S4),
    }
}

/// A press or Down shows the next page, Up the one before; the button beside it switches the backlight.
#[component]
pub fn LcdReadout(props: LcdReadoutProps, cx: Scope<LcdReadoutEvent>) -> impl IntoElement {
    let size = props.size;
    let filled = move || props.variant.get() == LcdReadoutVariant::Filled;
    let pages = move || props.lines.with(Vec::len).div_ceil(LINES);
    let chosen = linked_signal(move || props.value.get());
    let page = computed(move || chosen.get().min(pages().saturating_sub(1) as u32));
    let line = move |row: usize| props.lines.with(|l| l.get(page.get() as usize * LINES + row).cloned().unwrap_or_default());
    let shown = computed(move || [0, 1].map(|row| line(row).chars().chain(std::iter::repeat(' ')).take(COLUMNS).collect::<Vec<char>>()));
    let turn = move |by: i64| {
        if pages() < 2 {
            return;
        }
        let to = (i64::from(page.get()) + by).rem_euclid(pages() as i64) as u32;
        chosen.set(to);
        cx.emit(LcdReadoutEvent::Page(to));
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("down", keys, move |_| turn(1));
        on_key_with("up", keys, move |_| turn(-1));
    });
    let light = animated_value(1.0);
    let before = stored(page.get_untracked());
    effect(move || {
        let now = page.get();
        if before.replace(now) != now {
            light.set(0.0);
            animate(&light, 1.0, motion::BASE, motion::OUT);
        }
    });
    let lamp = signal(true);
    let letters = move || if lamp.get() { tones(filled()).0 } else { tones(filled()).0.opacity(opacity::DISABLED) };
    let character = move |row: usize, column: usize| {
        let letter = resized(text(move || shown.with(|lines| lines[row][column].to_string())), move || cell(size.get()).0).text_color(letters).bind_opacity(&light);
        state_transition(view())
            .w(move || cell(size.get()).1)
            .flex_shrink(1.0)
            .min_w(space::S0)
            .items_center()
            .rounded(space::S0_5)
            .bg(move || tones(filled()).1)
            .child(letter)
    };
    let row = move |row: usize| view().flex_row().gap(stroke::BORDER).children((0..COLUMNS).map(move |column| character(row, column)));
    let display = state_transition(screen(filled))
        .role(AccessibilityRole::Button)
        .focusable(true)
        .label(move || {
            let lines = spoken([0, 1].map(|row| SharedString::from(line(row).trim().to_string())));
            if lines.is_empty() { props.label.get() } else { format!("{}: {lines}", props.label.get()).into() }
        })
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press(move || turn(1))
        .cursor(Cursor::Pointer)
        .flex_shrink(1.0)
        .min_h(touch_min())
        .justify_center()
        .gap(stroke::BORDER)
        .p(space::S2)
        .style_when(move || !lamp.get() && !filled(), |s| s.bg(color::muted))
        .focus_visible(ringed)
        .child(row(0))
        .child(row(1));
    let switch = dynamic(move || {
        props.labels.with(|l| l.first().is_some_and(|name| says(name))).then(|| {
            let side = height(Size::Small);
            let toggle = nsh_base::toggle()
                .pressed(lamp)
                .accessibility_label(move || props.labels.with(|l| l.first().cloned()))
                .hit_slop(touch_slop(nsh_core::Size::new(side, side)))
                .on_change(move |on: &bool| {
                    lamp.set(*on);
                    cx.emit(LcdReadoutEvent::Backlight(*on));
                })
                .items_center()
                .justify_center()
                .size(side)
                .flex_shrink_0();
            face(toggle, || ButtonVariant::Outline)
                .rounded(radius::MD)
                .style_when(move || lamp.get(), |s| s.bg(color::accent).border_color(color::primary))
                .child(icon().glyph(move || if lamp.get() { IconGlyph::Sun } else { IconGlyph::Moon }).size(Size::Small))
        })
    });
    view().flex_row().items_center().flex_shrink(1.0).min_h(auto()).gap(space::S3).child(display).child(switch)
}
