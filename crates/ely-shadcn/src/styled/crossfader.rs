//! 0306 Crossfader: a horizontal cap blending two decks; the deck level bars follow the cap through the chosen curve with no engine work per frame, and the center detent is marked and spoken (reference image 4 fader slots, image 2 LED rows).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::{touch_height, touch_slop},
    behavior::dial::Dial,
    motion::state_transition,
    styled::text::typeset,
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`Crossfader`]; `slot` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CrossfaderVariant {
    /// A slot on the panel, an ink cap.
    #[default]
    Slot,
    /// An ink plate, an accent cap.
    Plate,
}

/// The props of [`Crossfader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CrossfaderProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The left deck, the right deck, then what screen readers say at the center detent.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The curve names: smooth, then sharp cut.
    #[prop(default)]
    pub curves: Prop<Vec<SharedString>>,
    /// The blend, from -1 (left deck) to 1 (right deck).
    #[prop(default)]
    pub value: Prop<f32>,
    /// The curve chosen: 0 smooth, 1 sharp cut.
    #[prop(default)]
    pub curve: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CrossfaderVariant>,
}

/// What a [`Crossfader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CrossfaderEvent {
    /// A drag ended or a key moved the blend to this value.
    Change(f32),
    /// Another curve was chosen.
    #[args(index)]
    Curve(u32),
}

/// A crossfader: the cap snaps in steps of 0.05 so the center is a detent; the sharp curve keeps each deck full until the last tenth of the throw.
#[component]
pub fn Crossfader(props: CrossfaderProps, cx: Scope<CrossfaderEvent>) -> impl IntoElement {
    let cap = space::S8.0;
    let wide = signal(space::S9.0 * 3.0);
    let span = move || (wide.get() - cap).max(0.0);
    let fade = Dial::new(props.value, Prop::from(-1.0), Prop::from(1.0), Prop::from(0.05), span(), false);
    effect(move || fade.resize(span()));
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let curve = signal(props.curve.get_untracked());
    effect(move || curve.set(props.curve.get()));
    let plate = move || props.variant.get() == CrossfaderVariant::Plate;
    let level = move |left: bool| {
        let s = span();
        let sharp = curve.get() == 1;
        let node = match (left, sharp) {
            (true, false) => fade.travel.interpolate(&[0.0, s], &[1.0, 0.0]),
            (false, false) => fade.travel.interpolate(&[0.0, s], &[0.0, 1.0]),
            (true, true) => fade.travel.interpolate(&[0.0, s * 0.9, s], &[1.0, 1.0, 0.0]),
            (false, true) => fade.travel.interpolate(&[0.0, s * 0.1, s], &[0.0, 1.0, 1.0]),
        };
        view().w_full().h(space::S1).bg(color::accent).bind_transform(TransformKind::ScaleX, &node).into_element()
    };
    let deck = move |left: bool| {
        view()
            .flex_1()
            .gap(space::S1)
            .child(typeset(text(move || word(if left { 0 } else { 1 })), text::MICRO).uppercase().text_color(move || if plate() { color::inverse_foreground() } else { color::foreground() }))
            .child(view().w_full().bg(color::led_off).child(dynamic(move || level(left))))
    };
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let scale = canvas(move || {
        let w = wide.get();
        let mid_y = touch_height(size::CONTROL_LARGE).0 / 2.0;
        let ink = if plate() { color::inverse_foreground() } else { color::foreground() };
        let mut p = Painter::new().fill_color(paint(ink)).fill_rect(cap / 2.0, mid_y - stroke::BORDER.0 / 2.0, w - cap, stroke::BORDER.0).stroke_color(paint(ink)).line_width(stroke::HAIRLINE.0);
        for i in 0..=20 {
            let x = cap / 2.0 + (w - cap) * i as f32 / 20.0;
            let reach = if i == 10 { space::S4.0 } else if i % 5 == 0 { space::S3.0 } else { space::S2.0 };
            p = p.begin_path().move_to(x, mid_y - reach).line_to(x, mid_y - space::S1.0).stroke();
        }
        p.line_width(stroke::BORDER.0).begin_path().move_to(w / 2.0, mid_y + space::S1.0).line_to(w / 2.0, mid_y + space::S4.0).stroke()
    })
    .absolute()
    .inset(space::S0);
    let thumb = view()
        .absolute()
        .top(space::S1)
        .bottom(space::S1)
        .left(space::S0)
        .w(px(cap))
        .rounded(radius::KEY)
        .items_center()
        .justify_center()
        .bg(move || if plate() { color::accent() } else { color::inverse() })
        .border(stroke::HAIRLINE)
        .border_color(color::foreground)
        .bind_transform(TransformKind::TranslateX, &fade.travel)
        .child(view().w(stroke::BORDER).h(space::S4).bg(move || if plate() { color::accent_foreground() } else { color::inverse_foreground() }));
    let rail = view()
        .relative()
        .w_full()
        .h(touch_height(size::CONTROL_LARGE))
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .hit_slop(move || touch_slop(nsh_core::Size::new(px(wide.get()), touch_height(size::CONTROL_LARGE))))
        .rounded(radius::MICRO)
        .border(stroke::FOCUS)
        .border_color(AdaptiveColor::TRANSPARENT)
        .focus(|s| s.border_color(color::ring))
        .child(scale)
        .child(thumb);
    let track = fade.control(
        rail,
        props.label,
        Prop::from(false),
        move |v| if v.abs() < 0.025 { word(2).to_string() } else { format!("{v:+.2}") },
        move |v| cx.emit(CrossfaderEvent::Change(v)),
    );
    let key = move |i: u32| {
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(props.curves.with(|c| c.get(i as usize).cloned().unwrap_or_default())))
            .selected(move || curve.get() == i)
            .on_press(move || {
                curve.set(i);
                cx.emit(CrossfaderEvent::Curve(i));
            })
            .h(touch_height(size::CONTROL_SMALL))
            .px(space::S2)
            .justify_center()
            .rounded(radius::MICRO)
            .border(stroke::HAIRLINE)
            .border_color(color::foreground)
            .bg(move || if curve.get() == i { color::foreground() } else { color::card() })
            .text_color(move || if curve.get() == i { color::background() } else { color::foreground() })
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(typeset(text(move || props.curves.with(|c| c.get(i as usize).cloned().unwrap_or_default())), text::MICRO).uppercase())
    };
    view()
        .w_full()
        .gap(space::S3)
        .p(space::S3)
        .rounded(radius::MICRO)
        .bg(move || if plate() { color::inverse() } else { AdaptiveColor::TRANSPARENT })
        .child(view().flex_row().gap(space::S4).child(deck(true)).child(deck(false)))
        .child(track)
        .child(view().flex_row().justify_center().gap(space::S2).child(key(0)).child(key(1)))
}
