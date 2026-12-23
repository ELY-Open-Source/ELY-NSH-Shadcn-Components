//! 0072 MonoReadout: an instrument readout in fixed-width digits over unlit 8 segments, framed with its label and unit (reference image 4 LCD readouts, image 5 0344 frequency field).

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{
        text::{measure, typeset},
        text_field::caption,
    },
    tokens::{TypeStyle, color, radius, space, stroke, text},
};

/// The look of a [`MonoReadout`]; `lcd` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MonoReadoutVariant {
    /// Ink window, lit digits over ghost segments (image 4 LCD).
    #[default]
    Lcd,
    /// Hairline frame on the page, ghost segments in the LED-off ink.
    Frame,
}

/// The props of [`MonoReadout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MonoReadoutProps {
    /// What it measures, above the window.
    pub label: Prop<SharedString>,
    /// The reading, as it should show: digits, a sign, a point.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The unit after the reading; empty shows none.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// How many places the window holds; the reading is right-aligned in it.
    #[prop(default = 6)]
    pub places: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<MonoReadoutVariant>,
    /// The digit type: 28, 20 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The digit type at `size`, always the mono face.
fn face(size: Size) -> TypeStyle {
    match size {
        Size::Small => TypeStyle { upper: false, ..text::LEAD },
        Size::Default => text::READOUT,
        Size::Large => TypeStyle { font: text::READOUT.font, ..text::READOUT_XL },
    }
}

/// The ghost: an 8 for each digit of `value` padded to `places`, keeping its points.
fn ghost(value: &str, places: usize) -> String {
    let lit: String = value.chars().map(|c| if c == '.' || c == ':' { c } else { '8' }).collect();
    let pad = places.saturating_sub(lit.chars().filter(|c| *c != '.' && *c != ':').count());
    format!("{}{}", "8".repeat(pad), lit)
}

/// A readout whose digits shrink to fit a window narrower than the reading; screen readers hear the label, reading and unit.
#[component]
pub fn MonoReadout(props: MonoReadoutProps) -> impl IntoElement {
    let lcd = move || props.variant.get() == MonoReadoutVariant::Lcd;
    let style = move || TypeStyle { weight: text::READOUT.weight, upper: false, ..face(props.size.get()) };
    let ghosted = move || SharedString::from(props.value.with(|v| ghost(v, props.places.get() as usize)));
    let room = signal(f32::INFINITY);
    let fit = computed(move || {
        let need = measure(&ghosted(), style());
        if room.get() + 0.5 >= need { 1.0 } else { room.get() / need }
    });
    let digits = move |content: Box<dyn Fn() -> SharedString>, lit: Option<bool>| {
        let k = move || if lit.is_some() { fit.get() } else { 1.0 };
        text(content)
            .font_family(move || style().font)
            .font_weight(FontWeight(text::READOUT.weight))
            .text_size(move || style().size * k())
            .line_height(move || style().line_height * k())
            .whitespace_nowrap()
            .text_right()
            .style_when(move || lit.is_none(), |s| s.invisible())
            .text_color(move || match (lit, lcd()) {
                (Some(true), true) => color::inverse_accent(),
                (Some(true), false) => color::foreground(),
                (_, true) => color::inverse_line(),
                (_, false) => color::led_off(),
            })
    };
    let layer = move |content: Box<dyn Fn() -> SharedString>, lit: bool| view().absolute().left(space::S0).right(space::S0).bottom(space::S0).child(digits(content, Some(lit)));
    view()
        .gap(space::S1)
        .items_start()
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .min_h(auto())
        .accessible(true)
        .label(move || SharedString::from(format!("{} {} {}", props.label.get(), props.value.get(), props.unit.get()).trim().to_string()))
        .child(caption(text(props.label).number_of_lines(1)))
        .child(
            view()
                .flex_row()
                .items_end()
                .max_w(relative(1.0))
                .gap(space::S2)
                .px(space::S3)
                .py(space::S1)
                .rounded(radius::MICRO)
                .border(stroke::BORDER)
                .border_color(move || if lcd() { color::inverse() } else { color::foreground() })
                .bg(move || if lcd() { color::inverse() } else { color::card() })
                .accessibility_elements_hidden(true)
                .child(
                    view()
                        .relative()
                        .flex_shrink(1.0)
                        .min_w(space::S0)
                        .overflow_hidden()
                        .on_layout(move |frame: &Bounds<Points>| room.set(frame.size.width.0))
                        .child(digits(Box::new(ghosted), None))
                        .child(layer(Box::new(ghosted), false))
                        .child(layer(Box::new(move || props.value.get()), true)),
                )
                .child(dynamic(move || {
                    (!props.unit.with(|u| u.is_empty())).then(|| typeset(text(props.unit), text::LABEL).pb(space::S1).text_color(move || if lcd() { color::inverse_foreground() } else { color::muted_foreground() }))
                })),
        )
}
