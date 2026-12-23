//! 0039 ColorSwatchPicker: the theme's ink, signal and trace colors as chips, a frame snapping around the chosen one (reference image 1 palette row, image 8 trace legend).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    motion::{animate, state_transition},
    styled::text_field::caption,
    tokens::{color, motion, radius, size, space, stroke},
};

/// The look of a [`ColorSwatchPicker`]; `grid` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ColorSwatchPickerVariant {
    /// Separate square chips that wrap.
    #[default]
    Grid,
    /// One joined strip, a bar under the chosen color.
    Strip,
}

/// The props of [`ColorSwatchPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorSwatchPickerProps {
    /// The heading above the swatches, shown upper case; screen readers name the group by it.
    pub label: Prop<SharedString>,
    /// What screen readers call each swatch, in the order of [`SWATCHES`]: ink, primary, accent, alert, traces 1–5, LED off.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The chosen swatch's index; the picker keeps what is chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ColorSwatchPickerVariant>,
    /// The swatch side: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing; every swatch drawn gray.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`ColorSwatchPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ColorSwatchPickerEvent {
    /// Another swatch was chosen: its index.
    #[args(index)]
    Change(u32),
}

/// The theme roles the swatches show, in order.
pub const SWATCHES: [fn() -> AdaptiveColor; 10] = [
    color::foreground,
    color::primary,
    color::primary,
    color::destructive,
    color::chart_1,
    color::chart_2,
    color::chart_3,
    color::chart_4,
    color::chart_5,
    color::muted,
];

/// The swatch side at `size`.
fn side(size: Size) -> Points {
    match size {
        Size::Small => size::CONTROL_SMALL,
        Size::Default => size::CONTROL,
        Size::Large => size::CONTROL_LARGE,
    }
}

/// Swatches the arrow keys move through and choose; the chosen frame scales in over `FAST`, following theme switches without a rebuild.
#[component]
pub fn ColorSwatchPicker(props: ColorSwatchPickerProps, cx: Scope<ColorSwatchPickerEvent>) -> impl IntoElement {
    let (variant, size, disabled) = (props.variant, props.size, props.disabled);
    let strip = move || variant.get() == ColorSwatchPickerVariant::Strip;
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let swatch = move |index: usize| {
        let on = move || chosen.get() as usize == index;
        let frame = animated_value(0.0);
        effect(move || animate(&frame, if on() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
        let fill = SWATCHES[index];
        state_transition(
            nsh_base::radio()
                .checked(move || on())
                .disabled(disabled)
                .accessibility_label(move || props.names.with(|n| n.get(index).cloned()))
                .on_change(move |_: &bool| {
                    chosen.set(index as u32);
                    cx.emit(ColorSwatchPickerEvent::Change(index as u32));
                })
                .hit_slop(move || touch_slop(nsh_core::Size::new(side(size.get()), side(size.get()))))
                .relative()
                .size(move || side(size.get()))
                .p(move || if strip() { space::S0 } else { space::S1 })
                .focus_visible(|s| s.bg(color::ring)),
        )
        .child(
            view()
                .size_full()
                .bg(move || if disabled.get() { color::muted_foreground() } else { fill() })
                .rounded(move || if strip() { radius::NONE } else { radius::SM })
                .border(move || if strip() { space::S0 } else { stroke::BORDER })
                .border_color(color::border),
        )
        .child(
            view()
                .absolute()
                .left(space::S0)
                .right(space::S0)
                .top(space::S0)
                .bottom(space::S0)
                .rounded(move || if strip() { radius::NONE } else { radius::MD })
                .border(move || if strip() { space::S0 } else { stroke::BORDER })
                .border_b(move || if strip() { space::S1 } else { stroke::BORDER })
                .border_color(color::foreground)
                .origin_bottom()
                .bind_transform(TransformKind::Scale, &frame),
        )
    };
    view().gap(space::S2).child(caption(text(props.label).number_of_lines(1))).child(
        nsh_base::radio_group()
            .accessibility_label(move || Some(props.label.get()))
            .flex_row()
            .flex_wrap()
            .gap(move || if strip() { space::S0 } else { space::S1 })
            .children((0..SWATCHES.len()).map(swatch)),
    )
}
