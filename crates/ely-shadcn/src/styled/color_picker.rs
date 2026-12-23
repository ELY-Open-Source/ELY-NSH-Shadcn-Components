//! 0260 ColorPicker: a color by saturation and brightness, hue and opacity, typed in HEX, RGB or HSL or taken from the theme's swatches, its contrast on the page read beside it (reference image 1 palette row, image 8 trace legend).

use nsh_core::{Color, TransformKind, element::StyleRefinement, prelude::*};

use crate::{
    IconGlyph, SegmentedControlVariant, Size, icon,
    adaptive::touch_height,
    motion::state_transition,
    styled::{color_swatch_picker::SWATCHES, segmented_control::segmented_control, text::typeset, text_field::caption},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`ColorPicker`]; `panel` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ColorPickerVariant {
    /// The saturation and brightness field over the hue and opacity rails.
    #[default]
    Panel,
    /// The hue rail and the typed value only.
    Compact,
}

/// The props of [`ColorPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorPickerProps {
    /// The heading above the picker, shown upper case; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The color, any CSS form (`#ff5a1f`); the picker keeps what is picked until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The words, in order: HEX, RGB, HSL, opacity, the eyedropper, the swatches, the contrast (`{n}`), AA pass, AA fail.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ColorPickerVariant>,
}

/// What a [`ColorPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ColorPickerEvent {
    /// A pick ended: the color in the chosen form.
    #[args(value)]
    Change(String),
}

/// The text contrast WCAG asks for at AA.
const AA: f32 = 4.5;

/// The relative luminance of `c` (WCAG 2).
fn luminance(c: Hsla) -> f32 {
    let rgb = c.to_rgb();
    let lin = |v: f32| if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    0.2126 * lin(rgb.r) + 0.7152 * lin(rgb.g) + 0.0722 * lin(rgb.b)
}

/// The contrast of `a` on `b`, from 1 to 21.
fn contrast(a: Hsla, b: Hsla) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// A color picker: the sample chip swells as a pick lands, the contrast badge turns vermilion under AA, and the thumbs are square crosshairs.
#[component]
pub fn ColorPicker(props: ColorPickerProps, cx: Scope<ColorPickerEvent>) -> impl IntoElement {
    let panel = move || props.variant.get() == ColorPickerVariant::Panel;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let parse = move |s: &str| match Color::parse(s) {
        Some(c) => {
            let hsla: Hsla = c.into();
            Some(hsla)
        }
        None => {
            log::warn!(target: "ely::color", "not a CSS color: {s}");
            None
        }
    };
    let picked = signal(parse(&props.value.get_untracked()).unwrap_or_else(|| nsh_core::prelude::color(color::accent())));
    effect(move || {
        if let Some(c) = parse(&props.value.get()) {
            picked.set(c);
        }
    });
    let format = signal(0u32);
    let formats = [nsh_base::ColorFormat::Hex, nsh_base::ColorFormat::Rgb, nsh_base::ColorFormat::Hsl];
    let ratio = computed(move || contrast(picked.get(), nsh_core::prelude::color(color::card())));
    let swell = animated_value(1.0);
    let thumb = |s: StyleRefinement| s.size(space::S4).rounded(radius::NONE).border(stroke::BORDER).border_color(color::foreground);
    let rail = move |channel: nsh_base::ColorChannel, name: Option<usize>| {
        nsh_base::color_slider()
            .color_space(nsh_base::ColorSpace::Hsb)
            .channel(channel)
            .accessibility_label(move || Some(name.map_or_else(|| props.label.get(), word)))
            .w_full()
            .h(touch_height(size::CONTROL_SMALL))
            .justify_center()
            .track_style(|s| s.h(space::S3).rounded(radius::NONE).border(stroke::HAIRLINE).border_color(color::foreground))
            .thumb_style(move |s| thumb(s).h(space::S5).w(space::S2))
    };
    let swatches = move || {
        view()
            .flex_row()
            .flex_wrap()
            .gap(space::S1)
            .accessible(true)
            .role(AccessibilityRole::Radiogroup)
            .label(move || word(5))
            .children(SWATCHES.iter().map(|role| {
                let paint = nsh_core::prelude::color(role());
                nsh_base::color_swatch()
                    .color(Some(paint))
                    .size(touch_height(size::CONTROL_SMALL))
                    .rounded(radius::KEY)
                    .border(stroke::HAIRLINE)
                    .border_color(color::border)
                    .selected_style(|s| s.border(stroke::FOCUS).border_color(color::ring))
            }))
    };
    let field = move || {
        state_transition(
            nsh_base::color_field()
                .format(move || formats[format.get() as usize])
                .accessibility_label(move || Some(word(format.get() as usize)))
                .flex_1()
                .min_w(space::S0)
                .h(touch_height(size::CONTROL))
                .px(space::S2)
                .rounded(radius::MICRO)
                .border(stroke::BORDER)
                .border_color(color::input)
                .bg(color::card)
                .focus_within(|s| s.border_color(color::ring))
                .font_family(text::INPUT.font)
                .text_size(text::INPUT.size)
                .text_color(color::card_foreground),
        )
    };
    let badge = move || {
        let pass = move || ratio.get() >= AA;
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .child(typeset(text(move || word(6).replace("{n}", &format!("{:.1}", ratio.get()))), text::LABEL).text_color(color::foreground))
            .child(state_transition(
                typeset(text(move || word(if pass() { 7 } else { 8 })), text::MICRO)
                    .px(space::S1)
                    .rounded(radius::KEY)
                    .border(stroke::HAIRLINE)
                    .border_color(move || if pass() { color::foreground() } else { color::destructive() })
                    .bg(move || if pass() { color::foreground() } else { AdaptiveColor::TRANSPARENT })
                    .text_color(move || if pass() { color::background() } else { color::destructive() }),
            ))
    };
    view()
        .w_full()
        .gap(space::S3)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(
            nsh_base::color_picker()
                .value(move || Some(picked.get()))
                .format(move || formats[format.get() as usize])
                .on_change(move |e: &nsh_base::ColorPickerEvent| {
                    if let nsh_base::ColorPickerEvent::Change(value, _) = e {
                        picked.set(*value);
                    }
                })
                .on_change_end(move |e: &nsh_base::ColorPickerEvent| {
                    if let nsh_base::ColorPickerEvent::ChangeEnd(_, formatted) = e {
                        if !reduce_motion() {
                            swell.keyframes([Keyframe::new(1.0), Keyframe::new(1.12), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
                        }
                        cx.emit(ColorPickerEvent::Change(formatted.to_string()));
                    }
                })
                .gap(space::S3)
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(space::S3)
                        .child(view().size(size::CONTROL_LARGE).rounded(radius::MICRO).border(stroke::BORDER).border_color(color::foreground).bg(move || AdaptiveColor::from(picked.get())).bind_transform(TransformKind::Scale, &swell))
                        .child(badge()),
                )
                .child(when(panel, move || {
                    nsh_base::color_area()
                        .accessibility_label(move || Some(props.label.get()))
                        .w_full()
                        .h(space::S9 * 2.5)
                        .panel_style(|s| s.rounded(radius::NONE).border(stroke::BORDER).border_color(color::foreground))
                        .thumb_style(move |s| thumb(s).bg(color::card))
                }))
                .child(rail(nsh_base::ColorChannel::Hue, None))
                .child(when(panel, move || view().gap(space::S1).child(typeset(text(move || word(3)), text::LABEL).text_color(color::muted_foreground)).child(rail(nsh_base::ColorChannel::Alpha, Some(3)))))
                .child(
                    view()
                        .flex_row()
                        .items_end()
                        .gap(space::S2)
                        .child(
                            segmented_control()
                                .label(SharedString::default())
                                .items(Prop::bind(move || vec![word(0), word(1), word(2)]))
                                .value(format)
                                .variant(SegmentedControlVariant::Solid)
                                .size(Size::Small)
                                .on_change(move |i: &u32| format.set(*i)),
                        )
                        .child(field())
                        .child(
                            nsh_base::color_eye_dropper()
                                .accessibility_label(move || Some(word(4)))
                                .size(touch_height(size::CONTROL))
                                .items_center()
                                .justify_center()
                                .rounded(radius::MICRO)
                                .border(stroke::BORDER)
                                .border_color(color::foreground)
                                .child(icon().glyph(IconGlyph::Eyedropper).size(Size::Small)),
                        ),
                )
                .child(swatches()),
        )
}
