//! 0095 Barcode: a Code 128 symbol, dark on a white tile in light and dark mode so that scanners read it, its value under the bars.

use barcoders::sym::code128::Code128;
use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{
        icon::{IconGlyph, icon},
        qr_code::{dark, light},
        text::typeset,
    },
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`Barcode`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BarcodeVariant {
    /// The bars with the value under them.
    #[default]
    Default,
    /// The bars alone.
    Compact,
}

/// The props of [`Barcode`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BarcodeProps {
    /// What it encodes: printable ASCII; a warning mark shows when it is empty, has other characters or its bars would be thinner than a pixel.
    pub value: Prop<SharedString>,
    /// What screen readers hear; empty reads the value.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BarcodeVariant>,
    /// The height of the bars: 32, 48 or 64 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The width of a module where there is room for it.
const MODULE: f32 = stroke::LINE.0;

/// The white kept on each side of the bars, as wide as the standard's ten modules.
const QUIET: Points = space::S5;

/// The mark that starts a symbol of letters, digits and signs.
const START: char = '\u{181}';

/// The height of the bars at `size`.
fn height(size: Size) -> Points {
    match size {
        Size::Small => space::S8,
        Size::Default => space::S12,
        Size::Large => space::S16,
    }
}

/// The width of a module when `count` of them share `room`: whole pixels, so that every bar is sharp; none when a pixel is too wide.
fn module(room: f32, count: usize) -> Option<f32> {
    let widest = (room / count.max(1) as f32).min(MODULE);
    let pixels = (widest * pixel_ratio()).floor();
    (pixels >= 1.0).then(|| pixels / pixel_ratio())
}

/// A barcode as wide as its value needs, its bars thinner where the space is narrower.
#[component]
pub fn Barcode(props: BarcodeProps) -> impl IntoElement {
    let size = props.size;
    let bars = computed(move || {
        let value = props.value.get();
        if value.is_empty() {
            return Vec::new();
        }
        if !value.chars().all(|c| matches!(c, ' '..='~')) {
            log::error!("a barcode cannot hold {value:?}: it has more than printable ASCII");
            return Vec::new();
        }
        Code128::new(format!("{START}{value}")).map(|code| code.encode()).inspect_err(|e| log::error!("a barcode cannot hold {value:?}: {e}")).unwrap_or_default()
    });
    let room = signal(None::<f32>);
    let readable = computed(move || bars.with(|bars| !bars.is_empty() && room.get().is_none_or(|room| module(room, bars.len()).is_some())));
    let symbol = canvas(move || {
        bars.with(|bars| {
            let Some((room, module)) = room.get().and_then(|room| Some((room, module(room, bars.len())?))) else { return Painter::new() };
            let mut x = round_to_nearest_pixel(px((room - module * bars.len() as f32) / 2.0)).0;
            let mut p = Painter::new().fill_color(nsh_core::prelude::color(dark()));
            for run in bars.chunk_by(|a, b| a == b) {
                let width = module * run.len() as f32;
                if run[0] == 1 {
                    p = p.fill_rect(x, 0.0, width, height(size.get()).0);
                }
                x += width;
            }
            p
        })
    })
    .w_full()
    .h(move || height(size.get()))
    .on_layout(move |b: &Bounds<Points>| room.set(Some(b.size.width.0)));
    view()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(move || if props.label.with(|l| l.is_empty()) { props.value.get() } else { props.label.get() })
        .self_start()
        .w_full()
        .max_w(move || px(bars.with(Vec::len) as f32 * MODULE) + (QUIET + stroke::BORDER) * 2.0)
        .gap(space::S2)
        .px(QUIET)
        .py(space::S4)
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(light)
        .text_color(dark)
        .child(symbol)
        .child(when(
            move || !readable.get(),
            || view().absolute().inset(space::S0).items_center().justify_center().child(icon().glyph(IconGlyph::Alert)),
        ))
        .child(when(
            move || props.variant.get() == BarcodeVariant::Default && readable.get(),
            move || typeset(text(props.value), text::MONO).text_center(),
        ))
}
