//! 0260 ColorPicker: a color by its saturation and brightness, hue and opacity, typed or taken from the theme's swatches, with its contrast against a card.

use nsh_core::{
    Color, TransformKind,
    element::{StyleRefinement, linked_signal},
    prelude::*,
};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::spring,
    styled::{
        button::{ButtonVariant, face},
        color_swatch_picker::SWATCHES,
        icon::{IconGlyph, IconVariant, icon},
        look::{either, named, ringed, says},
        text::typeset,
        text_field::{caption, field_box, field_height},
    },
    tokens::{TypeStyle, color, motion, opacity, radius, shadow, size, space, stroke, text},
};

/// The look of a [`ColorPicker`]; `panel` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ColorPickerVariant {
    /// The saturation and brightness area over the hue and opacity sliders.
    #[default]
    Panel,
    /// The hue slider, the typed value and the swatches.
    Compact,
}

/// The props of [`ColorPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorPickerProps {
    /// The heading above the picker; screen readers name the area and the hue slider by it.
    pub label: Prop<SharedString>,
    /// The color in any CSS form, such as `#ff5a1f`; the picker keeps what is picked until the app sets another, and starts at the primary color.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The words, in order: hex, RGB and HSL, the opacity slider, the eyedropper, the swatches, the contrast with `{n}`, enough contrast, too little.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ColorPickerVariant>,
}

/// What a [`ColorPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ColorPickerEvent {
    /// A drag ended, or a key, a swatch or the field changed the color: the color in the form shown.
    #[args(value)]
    Change(String),
}

/// The contrast WCAG asks of text at level AA.
const AA: f32 = 4.5;

/// The forms a color is written in, in the order of `labels`.
const FORMATS: [nsh_base::ColorFormat; 3] = [nsh_base::ColorFormat::Hex, nsh_base::ColorFormat::Rgb, nsh_base::ColorFormat::Hsl];

/// How large the sample is for a moment as a pick lands.
const LANDED: f32 = 1.2;

/// The relative luminance of `c` (WCAG 2).
fn luminance(c: Hsla) -> f32 {
    let rgb = c.to_rgb();
    let linear = |v: f32| if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    0.2126 * linear(rgb.r) + 0.7152 * linear(rgb.g) + 0.0722 * linear(rgb.b)
}

/// The contrast of `a` on `b`, from 1 to 21.
fn contrast(a: Hsla, b: Hsla) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// `value` as a color; empty is none, and one that is no color is logged.
fn parse(value: &str) -> Option<Hsla> {
    let parsed = Color::parse(value).map(Hsla::from);
    if parsed.is_none() && !value.is_empty() {
        log::warn!(target: "ely::color", "not a CSS color: {value}");
    }
    parsed
}

/// The lightest color of each side of the theme: a thumb's rim shows on any color.
fn rim() -> AdaptiveColor {
    AdaptiveColor { light: color::background().light, dark: color::foreground().dark }
}

/// A round thumb in the color under it, its rim light in either appearance.
fn thumb(style: StyleRefinement) -> StyleRefinement {
    style.size(space::S4).rounded(radius::FULL).border(stroke::LINE).border_color(rim).shadow(shadow::SM)
}

/// The soft ring around a thumb with the keyboard focus.
fn thumb_states() -> SharedString {
    format!("ring-ring/{} focus-visible:ring-[{}px]", opacity::RING * 100.0, stroke::RING.0).into()
}

/// The sample swells as a pick lands; the arrow keys move the area's and the sliders' thumbs.
#[component]
pub fn ColorPicker(props: ColorPickerProps, cx: Scope<ColorPickerEvent>) -> impl IntoElement {
    let panel = move || props.variant.get() == ColorPickerVariant::Panel;
    let word = move |at: usize| props.labels.with(|l| l.get(at).filter(|w| says(w)).cloned().unwrap_or_default());
    let given = computed(move || props.value.with(|v| parse(v)));
    let picked = linked_signal(move || given.get().unwrap_or_else(|| untracked(|| nsh_core::prelude::color(color::primary()))));
    let format = signal(0_usize);
    let ratio = computed(move || contrast(picked.get(), nsh_core::prelude::color(color::card())));
    let swell = animated_value(1.0);
    let called = move |at: usize| either(word(at), || props.label.get());
    let slider = move |channel: nsh_base::ColorChannel, name: Prop<SharedString>| {
        nsh_base::color_slider()
            .color_space(nsh_base::ColorSpace::Hsb)
            .channel(channel)
            .accessibility_label(move || Some(name.get()))
            .w_full()
            .h(touch_height(space::S4))
            .justify_center()
            .track_style(|s| s.h(space::S3).rounded(radius::FULL))
            .fill_thumb(true)
            .checkerboard_color(move || Some(nsh_core::prelude::color(color::border())))
            .thumb_style(thumb)
            .thumb_class(Some(thumb_states()))
    };
    let area = move || {
        nsh_base::color_area()
            .accessibility_label(move || Some(props.label.get()))
            .w_full()
            .h(space::S16 * 2.0)
            .panel_style(|s| s.rounded(radius::MD))
            .fill_thumb(true)
            .thumb_style(thumb)
            .thumb_class(Some(thumb_states()))
    };
    let sample = view()
        .size(size::ICON_SMALL)
        .flex_shrink_0()
        .rounded(radius::FULL)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(move || AdaptiveColor::from(picked.get()))
        .bind_transform(TransformKind::Scale, &swell);
    let written = nsh_base::color_field()
        .format(move || FORMATS[format.get()])
        .accessibility_label(move || Some(called(format.get())))
        .flex_1()
        .min_w(space::S0)
        .h_full()
        .font_family(text::CODE.font)
        .text_size(text::CODE.size)
        .text_color(color::foreground);
    let forms = face(nsh_base::button(), || ButtonVariant::Ghost)
        .accessibility_label(move || Some(SharedString::from(format!("{} {}", props.label.get(), word(format.get())).trim_end().to_string())))
        .on_press(move || format.update(|f| *f = (*f + 1) % FORMATS.len()))
        .min_w(touch_min())
        .h(touch_height(space::S6))
        .mr(-space::S2)
        .flex_row()
        .items_center()
        .justify_center()
        .gap(space::S1)
        .px(space::S1_5)
        .text_color(color::muted_foreground)
        .flex_shrink(1.0)
        .max_w(relative(0.5))
        .child(named(move || word(format.get()), move || text(move || word(format.get())).number_of_lines(1).flex_shrink(1.0)))
        .child(icon().glyph(IconGlyph::ChevronsUpDown).variant(IconVariant::Muted).size(Size::Small));
    let dropper = move || face(nsh_base::color_eye_dropper(), || ButtonVariant::Outline)
        .accessibility_label(move || Some(word(4)))
        .size(touch_height(field_height(Size::Default)))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .disabled_style(|s| s.hidden())
        .child(icon().glyph(IconGlyph::Eyedropper).size(Size::Small));
    let swatches = view().flex_row().flex_wrap().justify_between().gap(space::S1).accessible(true).role(AccessibilityRole::Radiogroup).label(move || called(5)).children(SWATCHES.iter().map(|role| {
        nsh_base::color_swatch()
            .color(move || Some(nsh_core::prelude::color(role())))
            .size(touch_height(space::S6))
            .rounded(radius::MD)
            .border(stroke::BORDER)
            .border_color(color::border)
            .selected_style(ringed)
            .focus_visible(ringed)
    }));
    let enough = move || ratio.get() >= AA;
    let tone = move || if enough() { color::success() } else { color::destructive() };
    let small = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };
    let judged = move || word(if enough() { 7 } else { 8 });
    let verdict = move || view()
        .flex_row()
        .items_center()
        .gap(space::S1)
        .px(space::S2)
        .py(space::S0_5)
        .rounded(radius::FULL)
        .bg(move || tone().opacity(opacity::TINT))
        .text_color(tone)
        .child(icon().glyph(move || if enough() { IconGlyph::Check } else { IconGlyph::Alert }).size(Size::Small))
        .flex_shrink(1.0)
        .max_w(relative(1.0))
        .child(typeset(text(judged).number_of_lines(1), small).flex_shrink(1.0));
    let ratio_line = move || SharedString::from(word(6).replace("{n}", &format!("{:.1}", ratio.get())));
    let heading = view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(space::S2)
        .child(caption(text(props.label).number_of_lines(1)).flex_grow(1.0).flex_shrink(1.0))
        .child(named(ratio_line, move || typeset(text(ratio_line), text::CAPTION).max_w(relative(1.0)).tabular_nums().text_color(color::muted_foreground)))
        .child(named(judged, verdict));
    let picker = nsh_base::color_picker()
        .value(move || Some(picked.get()))
        .format(move || FORMATS[format.get()])
        .on_change(move |e: &nsh_base::ColorPickerEvent| {
            if let nsh_base::ColorPickerEvent::Change(value, _) = e {
                picked.set(*value);
            }
        })
        .on_change_end(move |e: &nsh_base::ColorPickerEvent| {
            if let nsh_base::ColorPickerEvent::ChangeEnd(_, written) = e {
                swell.set(if reduce_motion() { 1.0 } else { LANDED });
                spring(&swell, 1.0, motion::SNAP);
                cx.emit(ColorPickerEvent::Change(written.to_string()));
            }
        })
        .gap(space::S3)
        .p(space::S3)
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(color::card)
        .child(when(panel, area))
        .child(slider(nsh_base::ColorChannel::Hue, props.label))
        .child(when(move || panel() && !word(3).is_empty(), move || slider(nsh_base::ColorChannel::Alpha, Prop::bind(move || word(3)))))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(field_box(view(), Prop::from(Size::Default), Prop::from(false), Prop::from(false)).flex_1().min_w(space::S0).h(touch_height(field_height(Size::Default))).child(sample).child(written).child(forms))
                .child(named(move || word(4), dropper)),
        )
        .child(swatches);
    view().w_full().gap(space::S2).child(heading).child(picker)
}
