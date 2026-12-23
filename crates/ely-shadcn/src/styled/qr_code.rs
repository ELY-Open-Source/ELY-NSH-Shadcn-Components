//! 0094 QrCode: a QR code, dark on a white tile in light and dark mode so that scanners read it.

use nsh_core::prelude::*;
use qrcode::{Color as Module, QrCode as Code};

use crate::{
    Size,
    styled::{
        look::says,
        icon::{IconGlyph, icon},
        text::typeset,
    },
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`QrCode`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum QrCodeVariant {
    /// Square modules.
    #[default]
    Default,
    /// Round modules and rounded corner marks.
    Round,
}

/// The props of [`QrCode`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QrCodeProps {
    /// What it encodes: a URL or any text; a warning mark shows when it is empty, too long or its modules would be smaller than a pixel.
    pub value: Prop<SharedString>,
    /// What screen readers hear; empty reads the value.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The line under it; empty shows none.
    #[prop(default)]
    pub caption: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<QrCodeVariant>,
    /// The side: 128, 192 or 256 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Modules of quiet zone on each side, as the standard asks.
const QUIET: usize = 4;

/// The side of a corner mark, in modules.
const MARK: usize = 7;

/// The dark of codes and of shades over pictures: the light theme's text, in both modes.
pub(crate) fn dark() -> AdaptiveColor {
    let text = color::foreground().light;
    AdaptiveColor { light: text, dark: text }
}

/// The white under codes and of text over pictures: the light theme's page, in both modes.
pub(crate) fn light() -> AdaptiveColor {
    let page = color::background().light;
    AdaptiveColor { light: page, dark: page }
}

/// The side at `size`.
fn side(size: Size) -> Points {
    match size {
        Size::Small => space::S16 * 2.0,
        Size::Default => space::S16 * 3.0,
        Size::Large => space::S16 * 4.0,
    }
}

/// The side of a module of a `width`-wide code at `size`.
fn module(size: Size, width: usize) -> f32 {
    side(size).0 / (width + 2 * QUIET) as f32
}

/// Whether module (`x`, `y`) of a `width`-wide code lies in a corner mark.
fn in_mark(x: usize, y: usize, width: usize) -> bool {
    let far = width - MARK;
    (x < MARK && (y < MARK || y >= far)) || (x >= far && y < MARK)
}

/// The dark modules of a `width`-wide code as squares whose edges fall on whole pixels, runs in a row joined.
fn squares(width: usize, cells: &[Module], module: f32) -> Painter {
    let edge = |k: usize| round_to_nearest_pixel(px((k + QUIET) as f32 * module)).0;
    let mut p = Painter::new().fill_color(nsh_core::prelude::color(dark()));
    for (y, row) in cells.chunks(width).enumerate() {
        let mut x = 0;
        for run in row.chunk_by(|a, b| a == b) {
            if run[0] == Module::Dark {
                p = p.fill_rect(edge(x), edge(y), edge(x + run.len()) - edge(x), edge(y + 1) - edge(y));
            }
            x += run.len();
        }
    }
    p
}

/// The dark modules of a `width`-wide code as dots, its corner marks as rings around a rounded center.
fn dots(width: usize, cells: &[Module], module: f32) -> Painter {
    let area = |x: usize, y: usize, modules: usize| {
        let at = |k: usize| px((k + QUIET) as f32 * module);
        Bounds::new(Point::new(at(x), at(y)), nsh_core::Size::new(px(modules as f32 * module), px(modules as f32 * module)))
    };
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let mut p = Painter::new().fill_color(paint(dark())).begin_path();
    for (i, _) in cells.iter().enumerate().filter(|(_, cell)| **cell == Module::Dark) {
        let (x, y) = (i % width, i / width);
        if !in_mark(x, y, width) {
            p = p.round_rect(area(x, y, 1), px(module / 2.0));
        }
    }
    p = p.fill();
    let far = width - MARK;
    for (x, y) in [(0, 0), (far, 0), (0, far)] {
        for (inset, fill) in [(0, dark()), (1, light()), (2, dark())] {
            let modules = MARK - 2 * inset;
            p = p.fill_color(paint(fill)).begin_path().round_rect(area(x + inset, y + inset, modules), px(modules as f32 * module / 4.0)).fill();
        }
    }
    p
}

/// A code on its tile; it shows at once and never moves, so that a scanner can read it.
#[component]
pub fn QrCode(props: QrCodeProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let code = computed(move || {
        let value = props.value.get();
        if value.is_empty() {
            return None;
        }
        Code::new(value.as_bytes())
            .map(|code| (code.width(), code.to_colors()))
            .inspect_err(|e| log::error!("a QR code cannot hold {} bytes: {e}", value.len()))
            .ok()
    });
    let readable = computed(move || code.with(|code| code.as_ref().is_some_and(|(width, _)| module(size.get(), *width) * pixel_ratio() >= 1.0)));
    let modules = canvas(move || {
        code.with(|code| {
            let Some((width, cells)) = code.as_ref().filter(|_| readable.get()) else { return Painter::new() };
            let module = module(size.get(), *width);
            match variant.get() {
                QrCodeVariant::Default => squares(*width, cells, module),
                QrCodeVariant::Round => dots(*width, cells, module),
            }
        })
    })
    .size_full();
    let tile = view()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(move || if !props.label.with(|l| says(l)) { props.value.get() } else { props.label.get() })
        .size(move || side(size.get()))
        .overflow_hidden()
        .rounded(radius::LG)
        .bg(light)
        .child(modules)
        .child(when(
            move || !readable.get(),
            || view().absolute().inset(space::S0).items_center().justify_center().text_color(dark).child(icon().glyph(IconGlyph::Alert)),
        ))
        .child(view().absolute().inset(space::S0).rounded(radius::LG).border(stroke::BORDER).border_color(color::border));
    view().self_start().max_w(relative(1.0)).gap(space::S2).child(tile).child(when(
        move || props.caption.with(|c| says(c)),
        move || typeset(text(props.caption), text::BODY).w(move || side(size.get())).text_center().text_color(color::muted_foreground),
    ))
}
