//! 0094 QrCode: a QR code on a ruled plate; it prints in from the top on mount and a vermilion scan rule sweeps it after (reference image 1 dot grid, image 2 HOLDBUTTON scan bar).

use nsh_core::{TransformKind, prelude::*};
use qrcode::{Color as Module, QrCode as Code};

use crate::{
    Size,
    motion::animate,
    styled::text_field::caption,
    tokens::{color, motion, radius, space, stroke},
};

/// The look of a [`QrCode`]; `ink` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum QrCodeVariant {
    /// Ink modules on a card plate.
    #[default]
    Ink,
    /// Ink modules, the three finder squares in vermilion.
    Accent,
}

/// The props of [`QrCode`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QrCodeProps {
    /// What it encodes.
    pub value: Prop<SharedString>,
    /// What screen readers hear.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The line under it; empty shows none.
    #[prop(default)]
    pub caption: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<QrCodeVariant>,
    /// The side: 192, 128 or 256 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Modules of quiet zone on each side.
const QUIET: usize = 4;

/// The side at `size`.
fn side(size: Size) -> Points {
    match size {
        Size::Small => space::S9 * 2.0,
        Size::Default => space::S9 * 3.0,
        Size::Large => space::S9 * 4.0,
    }
}

/// Whether module (`x`, `y`) of a `w`-wide code lies in a finder square.
fn finder(x: usize, y: usize, w: usize) -> bool {
    (x < 7 || x >= w - 7) && y < 7 || x < 7 && y >= w - 7
}

/// A code; it prints in over `EMPHASIS`, then the scan rule sweeps every `PULSE * 2`.
#[component]
pub fn QrCode(props: QrCodeProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let code = computed(move || match Code::new(props.value.get().as_bytes()) {
        Ok(code) => Some((code.width(), code.to_colors())),
        Err(e) => {
            log::error!("qr code for {:?} failed: {e}", props.value.get_untracked());
            None
        }
    });
    let (print, scan) = (animated_value(if reduce_motion() { 0.0 } else { 1.0 }), animated_value(0.0));
    animate(&print, 0.0, motion::EMPHASIS, motion::OUT);
    if !reduce_motion() {
        scan.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE * 2.0).delay(motion::EMPHASIS).infinite());
    }
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let modules = canvas(move || {
        let s = side(size.get()).0;
        let accent = variant.get() == QrCodeVariant::Accent;
        code.with(|code| {
            let Some((w, cells)) = code else { return Painter::new() };
            let m = s / (w + 2 * QUIET) as f32;
            let mut p = Painter::new();
            for y in 0..*w {
                let mut x = 0;
                while x < *w {
                    if cells[y * w + x] == Module::Light {
                        x += 1;
                        continue;
                    }
                    let (start, lit) = (x, accent && finder(x, y, *w));
                    while x < *w && cells[y * w + x] == Module::Dark && (accent && finder(x, y, *w)) == lit {
                        x += 1;
                    }
                    p = p.fill_color(paint(if lit { color::accent() } else { color::foreground() })).fill_rect((start + QUIET) as f32 * m, (y + QUIET) as f32 * m, (x - start) as f32 * m, m);
                }
            }
            p
        })
    })
    .size(move || side(size.get()));
    view()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(props.label)
        .self_start()
        .items_center()
        .gap(space::S2)
        .child(
            view()
                .relative()
                .overflow_hidden()
                .rounded(radius::MICRO)
                .border(stroke::HAIRLINE)
                .border_color(color::foreground)
                .bg(color::card)
                .child(modules)
                .child(view().absolute().inset(space::S0).bg(color::card).origin_bottom().bind_transform(TransformKind::ScaleY, &print))
                .child(view().absolute().left(space::S0).right(space::S0).top(space::S0).h(stroke::BORDER).bg(color::accent).bind_opacity(&scan.interpolate(&[0.0, 0.1, 0.9, 1.0], &[0.0, 1.0, 1.0, 0.0])).bind_transform(TransformKind::TranslateY, &scan.interpolate(&[0.0, 1.0], &[0.0, side(size.get_untracked()).0]))),
        )
        .child(dynamic(move || (!props.caption.with(|c| c.is_empty())).then(|| caption(text(props.caption)))))
}
