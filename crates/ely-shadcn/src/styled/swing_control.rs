//! 0338 SwingControl: one bar of note pairs; a drag across the strip pushes every offbeat late on the render thread, the readout counts the swing, and straight time snaps the offbeats home (reference image 5 graticule, image 3 key strips).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::{animate, state_transition},
    styled::{
        segmented_control::{SegmentedControlVariant, segmented_control},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`SwingControl`]; `paper` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SwingControlVariant {
    /// Ink notes on a bone strip.
    #[default]
    Paper,
    /// Accent notes on an ink strip.
    Ink,
}

/// The props of [`SwingControl`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwingControlProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The swing, 0 for straight to 1 for 75 percent.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The grid names, eighths first.
    #[prop(default)]
    pub grids: Prop<Vec<SharedString>>,
    /// The grid in use.
    #[prop(default)]
    pub grid: Prop<u32>,
    /// The readout with `{value}` and the straight legend.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SwingControlVariant>,
    /// The strip height: 48, 64 or 80 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`SwingControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SwingControlEvent {
    /// The swing changed.
    #[args(swing)]
    Change(f32),
    /// Another grid was chosen.
    #[args(index)]
    Grid(u32),
}

/// One percent of swing as a share of the range.
const STEP: f32 = 0.04;

/// A swing control: drag across the strip, or with focus use the arrow keys.
#[component]
pub fn SwingControl(props: SwingControlProps, cx: Scope<SwingControlEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S8.0 + space::S4.0,
        Size::Default => space::S9.0,
        Size::Large => space::S9.0 + space::S4.0,
    };
    let ink = move || props.variant.get() == SwingControlVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let (amount, grid, wide) = (signal(0.0f32), signal(0u32), signal(0.0f32));
    effect(move || amount.set(props.value.get().clamp(0.0, 1.0)));
    effect(move || grid.set(props.grid.get()));
    let pairs = move || if grid.get() == 0 { 4 } else { 8 };
    let drag = animated_value(0.0);
    effect(move || animate(&drag, amount.get() * wide.get(), motion::BASE, motion::OUT));
    let commit = move |to: f32| {
        let to = (to / STEP).round() * STEP;
        let to = to.clamp(0.0, 1.0);
        amount.set(to);
        animate(&drag, to * wide.get_untracked(), motion::FAST, motion::OUT);
        cx.emit(SwingControlEvent::Change(to));
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("right", keys.clone(), move |_| commit(amount.get_untracked() + STEP));
        on_key_with("left", keys.clone(), move |_| commit(amount.get_untracked() - STEP));
        on_key_with("0", keys.clone(), move |_| commit(0.0));
    });
    let percent = move || (50.0 + amount.get() * 25.0).round();
    let readout = move || if amount.get() == 0.0 { word(1) } else { SharedString::from(word(0).replace("{value}", &format!("{:.0}", percent()))) };
    let note = move || if ink() { color::inverse_accent() } else { color::foreground() };
    let staff = canvas(move || {
        let (w, h, n) = (wide.get(), tall(), pairs());
        let slot = w / n as f32;
        let line = if ink() { color::inverse_line() } else { color::border() };
        let mut p = Painter::new().stroke_color(nsh_core::prelude::color(line)).line_width(stroke::HAIRLINE.0).begin_path().move_to(0.0, h / 2.0).line_to(w, h / 2.0).stroke();
        for k in 0..n {
            let x = k as f32 * slot;
            p = p.begin_path().move_to(x, space::S2.0).line_to(x, h - space::S2.0).stroke().begin_path().move_to(x + slot * 0.75, h - space::S3.0).line_to(x + slot * 0.75, h - space::S2.0).stroke();
            p = p.fill_color(nsh_core::prelude::color(note())).fill_rect(x + stroke::BORDER.0, h / 2.0 - space::S2.0, slot * 0.4, space::S4.0);
        }
        p
    })
    .absolute()
    .inset(space::S0);
    let offbeats = move || {
        let (w, n) = (wide.get(), pairs());
        let slot = w / n as f32;
        let shift = drag.interpolate(&[0.0, w.max(1.0)], &[0.0, slot * 0.25]);
        view()
            .absolute()
            .inset(space::S0)
            .children((0..n).map(move |k| {
                view()
                    .absolute()
                    .left(px(k as f32 * slot + slot / 2.0 + stroke::BORDER.0))
                    .top(px(tall() / 2.0 - space::S2.0))
                    .w(px(slot * 0.4))
                    .h(space::S4)
                    .bg(color::accent)
                    .bind_transform(TransformKind::TranslateX, &shift)
            }))
            .into_element()
    };
    let strip = state_transition(view())
        .role(AccessibilityRole::Adjustable)
        .focusable(true)
        .label(props.label)
        .accessibility_value(move || Some(nsh_core::AccessibilityValue { min: Some(50.0), max: Some(75.0), now: Some(percent()), text: Some(readout().to_string().into()), ..Default::default() }))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .relative()
        .w_full()
        .h(move || touch_height(px(tall())))
        .overflow_hidden()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if ink() { color::inverse() } else { color::card() })
        .focus_visible(|s| s.border_color(color::ring))
        .hit_slop(move || touch_slop(nsh_core::Size::new(px(wide.get()), px(tall()))))
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .pan_values(Some(&drag), None)
        .on_pan_end(move |e: &PanEvent| commit(e.value_x.expect("a swing strip's pan binds X") / wide.get_untracked().max(1.0)))
        .child(staff)
        .child(dynamic(offbeats));
    view()
        .w_full()
        .gap(space::S2)
        .child(
            view()
                .flex_row()
                .justify_between()
                .items_center()
                .child(typeset(text(readout), text::READOUT).text_color(move || if amount.get() == 0.0 { color::muted_foreground() } else { color::foreground() }))
                .child(
                    segmented_control()
                        .label(props.label)
                        .items(props.grids)
                        .value(Prop::bind(move || grid.get()))
                        .variant(SegmentedControlVariant::Solid)
                        .size(Size::Small)
                        .on_change(move |i: &u32| {
                            grid.set(*i);
                            cx.emit(SwingControlEvent::Grid(*i));
                        }),
                ),
        )
        .child(strip)
}
