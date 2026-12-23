//! 0039 ColorSwatchPicker: one color of the theme's, as round swatches, the chosen one checked inside a ring.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{spring, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        look::{dimmed, ringed},
        text_field::caption,
    },
    tokens::{color, motion, radius, size, space, stroke},
};

/// The look of a [`ColorSwatchPicker`]; `grid` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ColorSwatchPickerVariant {
    /// Round swatches that wrap.
    #[default]
    Grid,
    /// The colors joined in one bar.
    Strip,
}

/// The props of [`ColorSwatchPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorSwatchPickerProps {
    /// The heading above the swatches; screen readers name the group by it.
    pub label: Prop<SharedString>,
    /// What screen readers call each swatch, in the order of [`SWATCHES`]: primary, gray, red, orange, amber, green, teal, blue, violet, rose.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The chosen swatch's index; the picker keeps what is chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ColorSwatchPickerVariant>,
    /// The swatch's diameter: 20, 24 or 32 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing.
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

/// The theme's colors that tell things apart, in order; each reads on the page in light and dark.
pub const SWATCHES: [fn() -> AdaptiveColor; 10] = [
    color::primary,
    color::muted_foreground,
    color::destructive,
    color::chart_3,
    color::warning,
    color::success,
    color::chart_2,
    color::chart_1,
    color::chart_4,
    color::chart_5,
];

/// The most swatches in a row of the joined bar on touch screens, where each is as wide as a finger.
const COLUMNS: f32 = 5.0;

/// The ring around a chosen swatch and the gap inside it.
const RIM: Points = Points(stroke::LINE.0 + space::S0_5.0);

/// The diameter of a swatch at `size`.
fn diameter(size: Size) -> Points {
    match size {
        Size::Small => space::S5,
        Size::Default => space::S6,
        Size::Large => space::S8,
    }
}

/// Swatches the arrow keys move through and choose; they follow the theme.
#[component]
pub fn ColorSwatchPicker(props: ColorSwatchPickerProps, cx: Scope<ColorSwatchPickerEvent>) -> impl IntoElement {
    let (size, disabled) = (props.size, props.disabled);
    let strip = move || props.variant.get() == ColorSwatchPickerVariant::Strip;
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let room = signal(size::TOUCH_MIN * COLUMNS);
    let across = move || diameter(size.get());
    let cell = move || touch_height(across() + RIM * 2.0);
    let swatch = move |index: usize| {
        let on = move || chosen.get() as usize == index;
        let pop = animated_value(if untracked(on) { 1.0 } else { 0.0 });
        effect(move || spring(&pop, if on() { 1.0 } else { 0.0 }, motion::SNAP));
        let paint = SWATCHES[index];
        // Made again with the size, which sets how far it grows.
        let halo = dynamic(move || {
            view()
                .absolute()
                .size(move || across() + RIM * 2.0)
                .rounded(radius::FULL)
                .border(stroke::LINE)
                .border_color(paint)
                .bind_opacity(&pop)
                .bind_transform(TransformKind::Scale, &pop.interpolate(&[0.0, 1.0], &[across().0 / (across() + RIM * 2.0).0, 1.0]))
                .style_when(strip, |s| s.hidden())
        });
        let dot = view()
            .items_center()
            .justify_center()
            .size(across)
            .rounded(radius::FULL)
            .bg(paint)
            .text_color(color::background)
            .style_when(strip, |s| s.size_full().rounded(radius::NONE))
            .child(view().bind_transform(TransformKind::Scale, &pop).child(icon().glyph(IconGlyph::Check).size(Size::Small)));
        let button = nsh_base::radio()
            .checked(move || on())
            .disabled(disabled)
            .accessibility_label(move || props.names.with(|n| n.get(index).cloned()))
            .on_change(move |_: &bool| {
                chosen.set(index as u32);
                cx.emit(ColorSwatchPickerEvent::Change(index as u32));
            })
            .relative()
            .items_center()
            .justify_center()
            .h(cell)
            .w(move || if strip() && !is_desktop() { Length::from(size::TOUCH_MIN) } else { Length::from(cell()) })
            .rounded(move || if strip() { radius::NONE } else { radius::FULL })
            .focus_visible(ringed)
            .child(halo)
            .child(dot);
        state_transition(button)
    };
    // A swatch without a name is not there.
    let named = move || props.names.with(|names| (0..SWATCHES.len()).filter(|at| names.get(*at).is_some_and(|n| !n.trim().is_empty())).collect::<Vec<_>>());
    let bar = nsh_base::radio_group()
        .accessibility_label(move || Some(props.label.get()))
        .flex_row()
        .flex_wrap()
        .gap(move || if strip() || !is_desktop() { space::S0 } else { space::S1 })
        // The first swatch, not its ring, lines up with the label; on touch screens it keeps its whole target instead.
        .ml(move || if strip() || !is_desktop() { space::S0 } else { -((cell() - across()) / 2.0).min(space::S2) })
        .style_when(strip, |s| s.self_start().max_w(relative(1.0)).rounded(radius::MD).overflow_hidden())
        .style_when(move || strip() && !is_desktop(), |s| s.w(move || size::TOUCH_MIN * (room.get().0 / size::TOUCH_MIN.0).floor().max(1.0)))
        .style_when(move || disabled.get(), dimmed)
        .child(each(named, |at: &usize| *at, move |at: ReadSignal<usize>, _: ReadSignal<usize>| swatch(at.get_untracked())));
    // As wide as the widest bar the place has room for.
    let ruler = view().h(space::S0).w(size::TOUCH_MIN * COLUMNS).max_w(relative(1.0)).on_layout(move |b: &Bounds<Points>| room.set(b.size.width));
    view().gap(space::S2).child(caption(text(props.label).number_of_lines(1))).child(view().child(ruler).child(bar))
}
