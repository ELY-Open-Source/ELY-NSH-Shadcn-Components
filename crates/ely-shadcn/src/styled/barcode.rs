//! 0095 Barcode: a Code 128 symbol with its value set in mono under it; on mount the bars print in left to right (reference image 4 serial plates, image 7 order book rules).

use barcoders::sym::code128::Code128;
use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`Barcode`]; `ink` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BarcodeVariant {
    /// Ink bars, the value under them.
    #[default]
    Ink,
    /// On a ruled card plate with a vermilion index tick, a serial plate.
    Plate,
}

/// The props of [`Barcode`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BarcodeProps {
    /// What it encodes: printable ASCII.
    pub value: Prop<SharedString>,
    /// What screen readers hear.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BarcodeVariant>,
    /// The bar height: 48, 32 or 64 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The bar height at `size`.
fn height(size: Size) -> Points {
    match size {
        Size::Small => space::S6,
        Size::Default => space::S8,
        Size::Large => space::S9,
    }
}

/// A module's width when there is room for it.
const MODULE: f32 = stroke::HAIRLINE.0 * 1.5;

/// A barcode one and a half points per module, narrower modules where the space is narrower; the bars print in over `EMPHASIS`.
#[component]
pub fn Barcode(props: BarcodeProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let bars = computed(move || match Code128::new(format!("\u{0181}{}", props.value.get())) {
        Ok(code) => code.encode(),
        Err(e) => {
            log::error!("barcode for {:?} failed: {e}", props.value.get_untracked());
            Vec::new()
        }
    });
    let print = animated_value(if reduce_motion() { 0.0 } else { 1.0 });
    animate(&print, 0.0, motion::EMPHASIS, motion::OUT);
    let drawn = signal(0.0_f32);
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let symbol = canvas(move || {
        let h = height(size.get()).0;
        let room = drawn.get();
        bars.with(|bars| {
            let module = if room > 0.0 && !bars.is_empty() { (room / bars.len() as f32).min(MODULE) } else { MODULE };
            let mut p = Painter::new().fill_color(paint(color::foreground()));
            let mut x = 0;
            while x < bars.len() {
                if bars[x] == 0 {
                    x += 1;
                    continue;
                }
                let start = x;
                while x < bars.len() && bars[x] == 1 {
                    x += 1;
                }
                p = p.fill_rect(start as f32 * module, 0.0, (x - start) as f32 * module, h);
            }
            p
        })
    })
    .w_full()
    .h(move || height(size.get()))
    .on_layout(move |b: &Bounds<Points>| drawn.set(b.size.width.0));
    let plate = move || variant.get() == BarcodeVariant::Plate;
    let natural = move || bars.with(|b| b.len()) as f32 * MODULE + space::S3.0 * 2.0 + if plate() { (space::S3.0 + stroke::HAIRLINE.0) * 2.0 } else { 0.0 };
    view()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(props.label)
        .self_start()
        .w_full()
        .max_w(move || px(natural()))
        .items_center()
        .gap(space::S1)
        .p(move || if plate() { space::S3 } else { space::S0 })
        .rounded(radius::MICRO)
        .border(move || if plate() { stroke::HAIRLINE } else { space::S0 })
        .border_color(color::foreground)
        .bg(move || if plate() { color::card() } else { AdaptiveColor::TRANSPARENT })
        .child(dynamic(move || plate().then(|| view().self_start().w(space::S3).h(stroke::BORDER).bg(color::accent))))
        .child(view().self_stretch().relative().px(space::S3).child(symbol).child(view().absolute().inset(space::S0).bg(move || if plate() { color::card() } else { color::background() }).origin_right().bind_transform(TransformKind::ScaleX, &print)))
        .child(typeset(text(props.value), text::BODY).text_color(color::foreground))
}
