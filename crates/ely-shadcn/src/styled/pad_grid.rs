//! 0314 PadGrid: a four-by-four drum pad field under a row of bank keys; switching bank slides the field in from the bank's side and lights its lamp (reference image 3 key strips, image 2 LED rows).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        drum_pad::{DrumPadEvent, DrumPadVariant, drum_pad},
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`PadGrid`]; `rubber` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PadGridVariant {
    /// Bone pads lighting in accent.
    #[default]
    Rubber,
    /// Ink pads lighting in signal color.
    Ink,
}

/// The props of [`PadGrid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PadGridProps {
    /// What screen readers call the grid.
    pub label: Prop<SharedString>,
    /// The sixteen pad names.
    #[prop(default)]
    pub pads: Prop<Vec<SharedString>>,
    /// The bank names.
    #[prop(default)]
    pub banks: Prop<Vec<SharedString>>,
    /// What screen readers call a pad with `{name}` and `{bank}`, then the velocity readout with `{value}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PadGridVariant>,
    /// The pad height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`PadGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PadGridEvent {
    /// A pad was hit: its index counted across banks, and its velocity.
    #[args(pad, velocity)]
    Hit(u32, u32),
    /// Another bank was chosen.
    #[args(index)]
    Bank(u32),
}

/// A pad grid: each bank reuses the same sixteen pads; a hit reports `bank × pads + pad`.
#[component]
pub fn PadGrid(props: PadGridProps, cx: Scope<PadGridEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let bank_name = move |i: usize| props.banks.with(|b| b.get(i).cloned().unwrap_or_default());
    let bank = signal(0_usize);
    let slide = animated_value(0.0);
    let pick = move |i: usize| {
        let from = bank.get_untracked();
        if i == from {
            return;
        }
        bank.set(i);
        if !reduce_motion() {
            let shift = if i > from { space::S6.0 } else { -space::S6.0 };
            slide.keyframes([Keyframe::new(shift), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
        }
        cx.emit(PadGridEvent::Bank(i as u32));
    };
    let key = move |i: usize| {
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(bank_name(i)))
            .selected(move || bank.get() == i)
            .on_press(move || pick(i))
            .flex_row()
            .items_center()
            .gap(space::S2)
            .h(touch_height(size::CONTROL))
            .px(space::S3)
            .rounded(radius::MICRO)
            .border(stroke::HAIRLINE)
            .border_color(color::foreground)
            .bg(move || if bank.get() == i { color::foreground() } else { color::card() })
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(view().size(space::S2).rounded(radius::PILL).bg(move || if bank.get() == i { color::signal() } else { color::led_off() }))
            .child(typeset(text(move || bank_name(i)), text::LABEL).text_color(move || if bank.get() == i { color::background() } else { color::foreground() }))
    };
    let field = drum_pad()
        .pads(props.pads)
        .labels(move || vec![word(1), SharedString::from(word(0).replace("{bank}", &bank_name(bank.get())))])
        .variant(move || if props.variant.get() == PadGridVariant::Ink { DrumPadVariant::Ink } else { DrumPadVariant::Rubber })
        .size(props.size)
        .on_hit(move |e: &DrumPadEvent| {
            let DrumPadEvent::Hit(pad, velocity) = e;
            let per = props.pads.with(Vec::len) as u32;
            cx.emit(PadGridEvent::Hit(bank.get_untracked() as u32 * per + pad, *velocity));
        });
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .gap(space::S3)
        .child(dynamic(move || view().flex_row().gap(space::S2).children((0..props.banks.with(Vec::len)).map(key)).into_element()))
        .child(view().w_full().bind_transform(TransformKind::TranslateX, &slide).bind_opacity(&slide.interpolate(&[-space::S6.0, 0.0, space::S6.0], &[0.3, 1.0, 0.3])).child(field))
}
