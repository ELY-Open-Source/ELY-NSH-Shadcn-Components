//! 0181 Dialog: a titled panel over a hatched backdrop in the look of reference images 2 and 10, in a native layer.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_slop,
    tokens::{color, hatch, radius, size, space, stroke, text},
};

/// The look of a [`Dialog`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DialogVariant {
    /// Bone panel, ink title bar rule (image 2 panels).
    #[default]
    Outline,
    /// The title's dot in the destructive color (image 2 DELETE RECORD).
    Destructive,
}

/// The backdrop behind a [`Dialog`]; `hatch` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DialogBackdrop {
    /// Opaque hatched backdrop (reference image 10).
    #[default]
    Hatch,
    /// Translucent ground scrim so underlying content stays visible.
    Dim,
}

/// The props of [`Dialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The title bar's text, shown upper case.
    pub title: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DialogVariant>,
    /// The backdrop behind the panel.
    #[prop(default)]
    pub backdrop: Prop<DialogBackdrop>,
    /// The widest the panel gets: 320, 384 or 576 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// The body.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// What a [`Dialog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DialogEvent {
    /// Escape, the back button or a press on the backdrop asked it to close.
    Close,
}

fn width(size: Size) -> f32 {
    match size {
        Size::Small => 5.0 * space::S9.0,
        Size::Default => 6.0 * space::S9.0,
        Size::Large => 9.0 * space::S9.0,
    }
}

/// A modal panel: a hatched backdrop, a title bar with a status dot, and the body; fades in unless motion is reduced.
#[component]
pub fn Dialog(props: DialogProps, cx: Scope<DialogEvent>) -> impl IntoElement {
    let title = text::TITLE;
    when(
        move || props.open.get(),
        move || {
            let dim = move || props.backdrop.get() == DialogBackdrop::Dim;
            // Pointer-only: keyboard and screen-reader users close the modal with Escape or the panel's actions.
            let backdrop_hatch = hatched()
                .style_when(dim, |s| s.hidden())
                .focusable(false)
                .accessibility_elements_hidden(true)
                .on_press(move || cx.emit(DialogEvent::Close));
            let backdrop_dim = view()
                .absolute()
                .inset(space::S0)
                .bg(color::background)
                .opacity(0.75)
                .style_when(move || !dim(), |s| s.hidden())
                .focusable(false)
                .accessibility_elements_hidden(true)
                .on_press(move || cx.emit(DialogEvent::Close));
            let dot = view().size(icon_dot()).rounded(radius::PILL).bg(move || {
                match props.variant.get() {
                    DialogVariant::Outline => color::foreground(),
                    DialogVariant::Destructive => color::destructive(),
                }
            });
            let heading = text(props.title)
                .flex_1()
                .font_family(title.font)
                .font_weight(FontWeight(title.weight))
                .text_size(title.size)
                .line_height(title.line_height)
                .uppercase()
                .text_color(color::card_foreground)
                .role(AccessibilityRole::Header);
            let bar = view()
                .flex_row()
                .items_center()
                .gap(space::S3)
                .h(size::PANEL_HEADER)
                .px(space::S4)
                .border_b(stroke::BORDER)
                .border_color(color::border)
                .child(heading)
                .child(dot);
            let body = view().p(space::S4).gap(space::S3).child(props.children);
            let panel = view()
                .w_full()
                .max_w(move || px(width(props.size.get())))
                .rounded(radius::STANDARD)
                .border(stroke::BORDER)
                .border_color(color::border)
                .bg(color::card)
                .overflow_hidden()
                // Swallows presses so they do not reach the backdrop; neither a Tab stop nor an element screen readers meet.
                .focusable(false)
                .accessible(false)
                .on_press(|| {})
                .child(bar)
                .child(body);
            let layer = view()
                .flex_1()
                .items_center()
                .justify_center()
                .p(space::S4)
                .child(backdrop_hatch)
                .child(backdrop_dim)
                .child(panel);
            nsh_base::dialog()
                .label(props.title)
                .animation(move || {
                    if reduce_motion() {
                        ModalAnimation::None
                    } else {
                        ModalAnimation::Fade
                    }
                })
                .on_cancel(move || cx.emit(DialogEvent::Close))
                .child(layer)
        },
    )
}

/// The hatched backdrop of a modal layer, filling its parent and taking presses across it (image 10 hatching).
pub(crate) fn hatched() -> CanvasView {
    let area = signal((0.0_f32, 0.0_f32));
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    canvas(move || {
        let (w, h) = area.get();
        let step = hatch::PITCH.0;
        let mut p = Painter::new()
            .fill_color(paint(color::background()))
            .fill_rect(0.0, 0.0, w, h)
            .stroke_color(paint(color::hatch()))
            .line_width(hatch::STROKE.0)
            .begin_path();
        let mut x = -h;
        while x < w {
            p = p.move_to(x, h).line_to(x + h, 0.0);
            x += step;
        }
        p.stroke()
    })
    .absolute()
    .inset(space::S0)
    .on_layout(move |frame: &Bounds<Points>| area.set((frame.size.width.0, frame.size.height.0)))
    .hit_slop(move || {
        let (w, h) = area.get();
        touch_slop(nsh_core::Size::new(px(w), px(h)))
    })
}

/// The title bar's status dot (image 2 panel headers).
fn icon_dot() -> Points {
    crate::tokens::icon::INDICATOR + crate::tokens::icon::INDICATOR
}
