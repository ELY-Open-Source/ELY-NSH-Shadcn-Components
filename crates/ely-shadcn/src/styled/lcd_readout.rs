//! 0319 LcdReadout: a 16x2 character LCD; a new page types in behind a sweeping block cursor, line two after line one, and a lamp key fades the backlight (reference image 4 LCD window, image 2 lamp keys).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of an [`LcdReadout`]; `backlit` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LcdReadoutVariant {
    /// Accent characters in an ink window, the backlight a signal glow.
    #[default]
    Backlit,
    /// Ink characters on a bone window, the backlight an accent tint.
    Reflective,
}

/// The props of [`LcdReadout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LcdReadoutProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The lines, two to a page, each cut at 16 characters.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// What screen readers call the backlight key.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The page shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LcdReadoutVariant>,
    /// The character cell: 8, 12 or 16 pt wide.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What an [`LcdReadout`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LcdReadoutEvent {
    /// Another page was chosen.
    #[args(index)]
    Page(u32),
    /// The backlight turned on or off.
    #[args(on)]
    Backlight(bool),
}

/// Characters to a line.
const COLUMNS: usize = 16;

/// An LCD: a press or the arrow keys step the pages; the lamp key switches the backlight.
#[component]
pub fn LcdReadout(props: LcdReadoutProps, cx: Scope<LcdReadoutEvent>) -> impl IntoElement {
    let cell = move || match props.size.get() {
        Size::Small => space::S2.0,
        Size::Default => space::S3.0,
        Size::Large => space::S4.0,
    };
    let lit = move || props.variant.get() == LcdReadoutVariant::Backlit;
    let page = signal(props.value.get_untracked());
    effect(move || page.set(props.value.get()));
    let pages = move || props.lines.with(Vec::len).div_ceil(2).max(1) as u32;
    let line = move |row: usize| props.lines.with(|l| l.get(page.get() as usize * 2 + row).map(|s| format!("{:<COLUMNS$.COLUMNS$}", s.to_string())).unwrap_or_else(|| " ".repeat(COLUMNS)));
    let turn = move |by: i32| {
        let to = (page.get_untracked() as i32 + by).rem_euclid(pages() as i32) as u32;
        page.set(to);
        cx.emit(LcdReadoutEvent::Page(to));
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("down", keys.clone(), move |_| turn(1));
        on_key_with("up", keys.clone(), move |_| turn(-1));
    });
    let (glow, backlight) = (animated_value(1.0), signal(true));
    let switch = move || {
        let on = !backlight.get_untracked();
        backlight.set(on);
        animate(&glow, if on { 1.0 } else { 0.0 }, motion::SLOW, motion::OUT);
        cx.emit(LcdReadoutEvent::Backlight(on));
    };
    let ink = move || if lit() { color::inverse_accent() } else { color::foreground() };
    let ghost = move || if lit() { color::inverse_line() } else { color::led_off() };
    let window = move || if lit() { color::inverse() } else { color::card() };
    let row = move |r: usize| {
        let sweep = animated_value(1.0);
        effect(move || {
            page.get();
            if reduce_motion() {
                return;
            }
            let ms = motion::FAST / 4.0 * COLUMNS as f32;
            sweep.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(ms).easing(motion::LINEAR).delay(r as f32 * ms));
        });
        let wide = move || cell() * COLUMNS as f32;
        view()
            .relative()
            .flex_row()
            .overflow_hidden()
            .child(dynamic(move || {
                let (c, chars): (f32, Vec<char>) = (cell(), line(r).chars().collect());
                view()
                    .flex_row()
                    .children(chars.into_iter().map(move |ch| {
                        view()
                            .w(px(c))
                            .h(px(c * 1.6))
                            .items_center()
                            .justify_center()
                            .border(stroke::HAIRLINE)
                            .border_color(AdaptiveColor::TRANSPARENT)
                            .bg(ghost)
                            .child(text(ch.to_string()).font_family(text::READOUT.font).font_weight(FontWeight(text::READOUT.weight)).text_size(px(c * 1.2)).line_height(px(c * 1.6)).text_color(ink))
                    }))
                    .into_element()
            }))
            .child(view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(move || px(wide())).bg(window).bind_transform(TransformKind::TranslateX, &sweep.interpolate(&[0.0, 1.0], &[0.0, wide()])))
            .child(view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(move || px(cell())).bg(ink).bind_transform(TransformKind::TranslateX, &sweep.interpolate(&[0.0, 1.0], &[0.0, wide()])).bind_opacity(&sweep.interpolate(&[0.0, 0.95, 1.0], &[1.0, 1.0, 0.0])))
    };
    let screen = state_transition(view())
        .role(AccessibilityRole::Button)
        .focusable(true)
        .label(move || SharedString::from(format!("{}: {} {}", props.label.get(), line(0).trim(), line(1).trim())))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press(move || turn(1))
        .relative()
        .p(space::S2)
        .gap(space::S1)
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(move || if lit() { color::inverse() } else { color::foreground() })
        .bg(window)
        .overflow_hidden()
        .focus_visible(|s| s.border_color(color::ring))
        .child(view().absolute().inset(space::S0).bg(move || if lit() { color::signal() } else { color::accent() }).bind_opacity(&glow.interpolate(&[0.0, 1.0], &[0.0, 0.12])))
        .child(row(0))
        .child(row(1));
    let lamp = state_transition(nsh_base::button())
        .accessibility_label(move || props.labels.with(|l| l.first().cloned()))
        .selected(backlight)
        .on_press(switch)
        .items_center()
        .justify_center()
        .size(touch_height(size::CONTROL_SMALL))
        .rounded(radius::MICRO)
        .border(stroke::HAIRLINE)
        .border_color(color::foreground)
        .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
        .child(view().size(space::S2).rounded(radius::PILL).bg(move || if backlight.get() { color::signal() } else { color::led_off() }));
    view().flex_row().items_center().self_start().gap(space::S2).child(screen).child(lamp)
}
