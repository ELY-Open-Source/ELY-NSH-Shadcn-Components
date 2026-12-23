//! 0252 PdfViewer: a document's pages, drawn by the app as pictures; paging slides the sheet across or scrolls the stack, zoom snaps the width and eases the scale, the thumbnail rail marks the page in view (reference image 1 drawing sheets, image 2 key rows, image 5 page counter).

use nsh_core::{ResizeMode, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        button::{ButtonVariant, button},
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        text::typeset,
    },
    tokens::{color, motion, space, stroke, text},
};

/// The look of a [`PdfViewer`]; `scroll` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PdfViewerVariant {
    /// Pages stacked in a scroll, with a thumbnail rail on desktop.
    #[default]
    Scroll,
    /// One page at a time.
    Single,
}

/// The props of [`PdfViewer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PdfViewerProps {
    /// What screen readers call the document.
    pub label: Prop<SharedString>,
    /// Each page as a picture.
    #[prop(default)]
    pub pages: Prop<Vec<SharedString>>,
    /// The page shown, from 0.
    #[prop(default)]
    pub value: Prop<u32>,
    /// A page's width over its height.
    #[prop(default = 0.707)]
    pub ratio: Prop<f32>,
    /// The counter (`{n}`, `{total}`), previous, next, zoom in, zoom out, fit width, loading, the error title, the error body and the thumbnail rail, in that order.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PdfViewerVariant>,
}

/// What a [`PdfViewer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PdfViewerEvent {
    /// The page in view changed.
    #[args(page)]
    Page(u32),
}

/// Zoom steps in percent; 100 fits the width.
const ZOOM: (u32, u32, u32) = (50, 200, 25);

/// Pages the keys, the rail or a scroll bring into view; zoom from half to twice the width.
#[component]
pub fn PdfViewer(props: PdfViewerProps, cx: Scope<PdfViewerEvent>) -> impl IntoElement {
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let single = move || props.variant.get() == PdfViewerVariant::Single;
    let total = move || props.pages.with(Vec::len);
    let page = signal(props.value.get_untracked());
    effect(move || page.set(props.value.get()));
    let zoom = signal(100_u32);
    let width = signal(0.0_f32);
    let failed = signal(false);
    let pane = element_ref();
    let (swing, swell) = (animated_value(0.0), animated_value(1.0));
    let sheet_w = move || width.get() * zoom.get() as f32 / 100.0;
    let pitch = move || sheet_w() / props.ratio.get().max(0.1) + space::S4.0;
    let go = move |to: u32| {
        let last = total().saturating_sub(1) as u32;
        let next = to.min(last);
        let from = page.get_untracked();
        if next == from {
            return;
        }
        page.set(next);
        cx.emit(PdfViewerEvent::Page(next));
        if single() {
            swing.set(if next > from { space::S6.0 } else { -space::S6.0 });
            animate(&swing, 0.0, motion::BASE, motion::OUT);
        } else {
            pane.scroll_to(Point::new(px(0.0), px(pitch() * next as f32)), !reduce_motion());
        }
    };
    let set_zoom = move |to: u32| {
        let before = zoom.get_untracked();
        let after = to.clamp(ZOOM.0, ZOOM.1);
        zoom.set(after);
        swell.set(before as f32 / after as f32);
        animate(&swell, 1.0, motion::BASE, motion::OUT);
    };
    let sheet = move |i: usize| {
        let src = props.pages.with(|p| p.get(i).cloned().unwrap_or_default());
        view()
            .relative()
            .w(move || px(sheet_w()))
            .aspect_ratio(props.ratio)
            .bg(color::background)
            .border(stroke::HAIRLINE)
            .border_color(color::foreground)
            .child(nsh_core::element::image(move || nsh_core::element::ImageSrc::from(src.clone())).absolute().inset(space::S0).object_fit(ResizeMode::Contain).fade_duration(motion::SLOW).on_error(move |message: &str| {
                log::error!("pdf page {i} failed: {message}");
                failed.set(true);
            }))
            .child(view().absolute().right(space::S0).bottom(space::S0).px(space::S1).bg(color::inverse).child(typeset(text(format!("{:02}", i + 1)), text::MICRO).text_color(color::inverse_foreground)))
    };
    let counter = move || SharedString::from(name(0).replace("{n}", &(page.get() + 1).to_string()).replace("{total}", &total().to_string()));
    let tools = view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(space::S2)
        .pb(space::S2)
        .border_b(stroke::BORDER)
        .border_color(color::foreground)
        .child(icon_button().glyph(IconGlyph::Previous).label(Prop::bind(move || name(1))).variant(IconButtonVariant::Outline).size(Size::Small).disabled(Prop::bind(move || page.get() == 0)).on_press(move || go(page.get_untracked().saturating_sub(1))))
        .child(typeset(text(counter), text::LABEL).text_color(color::foreground).min_w(space::S9))
        .child(icon_button().glyph(IconGlyph::Next).label(Prop::bind(move || name(2))).variant(IconButtonVariant::Outline).size(Size::Small).disabled(Prop::bind(move || page.get() as usize + 1 >= total())).on_press(move || go(page.get_untracked() + 1)))
        .child(view().flex_1())
        .child(icon_button().glyph(IconGlyph::Minus).label(Prop::bind(move || name(4))).variant(IconButtonVariant::Quiet).size(Size::Small).disabled(Prop::bind(move || zoom.get() <= ZOOM.0)).on_press(move || set_zoom(zoom.get_untracked().saturating_sub(ZOOM.2))))
        .child(typeset(text(move || SharedString::from(format!("{:03}%", zoom.get()))), text::LABEL).text_color(color::foreground))
        .child(icon_button().glyph(IconGlyph::Plus).label(Prop::bind(move || name(3))).variant(IconButtonVariant::Quiet).size(Size::Small).disabled(Prop::bind(move || zoom.get() >= ZOOM.1)).on_press(move || set_zoom(zoom.get_untracked() + ZOOM.2)))
        .child(button().label(Prop::bind(move || name(5))).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || set_zoom(100)));
    let rail = dynamic(move || {
        scroll().w(space::S9).children((0..total()).map(move |i| {
            let src = props.pages.with(|p| p.get(i).cloned().unwrap_or_default());
            state_transition(nsh_base::button())
                .accessibility_label(Some(SharedString::from(format!("{:02}", i + 1))))
                .on_press(move || go(i as u32))
                .p(space::S1)
                .min_h(touch_height(space::S6))
                .border_l(stroke::BORDER * 2.0)
                .border_color(move || if page.get() as usize == i { color::accent() } else { AdaptiveColor::TRANSPARENT })
                .focus_visible(|s| s.bg(color::muted))
                .child(view().w_full().aspect_ratio(props.ratio).bg(color::background).border(stroke::HAIRLINE).border_color(color::border).child(nsh_core::element::image(move || nsh_core::element::ImageSrc::from(src.clone())).size_full().object_fit(ResizeMode::Contain)))
                .child(typeset(text(format!("{:02}", i + 1)), text::MICRO).text_color(color::muted_foreground))
        }).collect::<Vec<_>>())
    });
    let stack = dynamic(move || view().items_center().gap(space::S4).py(space::S4).children((0..total()).map(sheet).collect::<Vec<_>>()));
    let one = dynamic(move || {
        let at = page.get() as usize;
        view().items_center().py(space::S4).bind_transform(TransformKind::TranslateX, &swing).children((at..total().min(at + 1)).map(sheet).collect::<Vec<_>>())
    });
    let document = scroll()
        .element_ref(&pane)
        .flex_1()
        .h(space::S9 * 8.0)
        .bg(color::muted)
        .on_layout(move |b: &Bounds<Points>| width.set((b.size.width.0 - space::S8.0).max(0.0)))
        .on_scroll(move |e: &ScrollEvent| {
            if single() || pitch() <= 0.0 {
                return;
            }
            let here = ((e.offset.y.0 + e.size.height.0 / 2.0) / pitch()).floor().max(0.0) as u32;
            if here != page.get_untracked() && (here as usize) < total() {
                page.set(here);
                cx.emit(PdfViewerEvent::Page(here));
            }
        })
        .child(view().origin_top().bind_transform(TransformKind::Scale, &swell).child(view().style_when(move || single(), |s| s.hidden()).child(stack)).child(view().style_when(move || !single(), |s| s.hidden()).child(one)));
    let notice = view()
        .absolute()
        .inset(space::S0)
        .items_center()
        .justify_center()
        .gap(space::S1)
        .bg(color::muted)
        .style_when(move || total() > 0 && !failed.get(), |s| s.hidden())
        .child(typeset(text(move || if failed.get() { name(7) } else { name(6) }), text::TITLE).text_color(move || if failed.get() { color::accent() } else { color::foreground() }))
        .child(typeset(text(move || name(8)), text::BODY).text_color(color::muted_foreground).style_when(move || !failed.get(), |s| s.hidden()));
    let thumbs = view()
        .accessible(true)
        .role(AccessibilityRole::List)
        .label(Prop::bind(move || name(9)))
        .style_when(move || single() || !is_desktop(), |s| s.hidden())
        .child(rail);
    view()
        .accessible(true)
        .label(props.label)
        .gap(space::S2)
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .min_h(auto())
        .on_key_down(move |e: &KeyEvent| match e.key.as_ref() {
            "PageDown" => go(page.get_untracked() + 1),
            "PageUp" => go(page.get_untracked().saturating_sub(1)),
            _ => {}
        })
        .child(tools)
        .child(view().relative().flex_row().gap(space::S2).child(thumbs).child(document).child(notice))
}
