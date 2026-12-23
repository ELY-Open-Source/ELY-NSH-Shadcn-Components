//! 0252 PdfViewer: a document's pages, drawn by the app as pictures, under one toolbar that turns pages and zooms, with a rail of thumbnails.

use nsh_core::{ResizeMode, TransformKind, prelude::*};

use crate::{
    Size,
    motion::{animate, duration, state_transition},
    styled::{
        file_list::{button_gap, ringed_inside},
        file_preview::notice,
        file_upload::word,
        icon::{IconGlyph, IconVariant, icon},
        icon_button::{IconButtonVariant, icon_button},
        image::shape,
        look::{named, ringed, self},
        qr_code::light,
        text::{fill, typeset},
    },
    tokens::{color, motion, radius, shadow, size, space, stroke, text},
};

/// The look of a [`PdfViewer`]; `scroll` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PdfViewerVariant {
    /// Every page in one scroll, a rail of thumbnails beside it on desktop.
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
    /// Each page as a picture; while there are none, the viewer says that it loads.
    #[prop(default)]
    pub pages: Prop<Vec<SharedString>>,
    /// The page in view, from 0; the viewer keeps where the user went until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// A page's width over its height; that of A4 where it is no number over 0.
    #[prop(default = A4)]
    pub ratio: Prop<f32>,
    /// The texts, in order: the counter (`{n}`, `{total}`), previous page, next page, zoom in, zoom out, fit to width, loading, the title and the line of a page that fails, the thumbnails; a button without its text is not shown.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PdfViewerVariant>,
}

/// What a [`PdfViewer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PdfViewerEvent {
    /// Another page came into view: its index.
    #[args(page)]
    Page(u32),
}

/// The least, the most and the step of the zoom in percent; 100 fits the width.
const ZOOM: (u32, u32, u32) = (50, 200, 25);

/// The zoom that fits the width.
const FIT: u32 = 100;

/// The height of the pages' window.
const HEIGHT: Points = px(space::S16.0 * 8.0);

/// The room beside the pages.
const EDGE: Points = space::S6;

/// The room over, between and under the pages.
const GAP: Points = space::S4;

/// The width of the rail's thumbnails.
const THUMB: Points = space::S16;

/// The width of an A4 page over its height.
const A4: f32 = 0.707;

/// A quiet button of the toolbar, named by text `at` of `labels`, that takes no presses while `off`.
fn tool(glyph: IconGlyph, labels: Prop<Vec<SharedString>>, at: usize, off: impl Fn() -> bool + Copy + 'static, press: impl Fn() + Copy + 'static) -> AnyElement {
    let name = move || word(labels, at);
    named(name, move || {
        icon_button().glyph(glyph).label(Prop::bind(name)).variant(IconButtonVariant::Ghost).size(Size::Small).disabled(Prop::bind(off)).on_press(press)
    })
}

/// Of `total` pages `pitch` apart, the one in view in a window `height` high whose top is `offset` down: `now` while none shows more of itself, else the first that shows the most.
fn in_view(offset: f32, height: f32, pitch: f32, total: usize, now: usize) -> usize {
    let at = |down: f32| ((down / pitch).max(0.0) as usize).min(total.saturating_sub(1));
    let shown = |page: usize| ((page + 1) as f32 * pitch).min(offset + height) - (page as f32 * pitch + GAP.0).max(offset);
    let near = at(offset)..=at(offset + height);
    let most = near.clone().map(shown).fold(0.0, f32::max) - stroke::BORDER.0;
    if near.contains(&now) && shown(now) >= most { now } else { near.clone().find(|&page| shown(page) >= most).unwrap_or(now) }
}

/// Page `src`, whole.
fn drawn(src: impl Fn() -> SharedString + 'static) -> nsh_core::element::Image {
    nsh_core::element::image(move || nsh_core::element::ImageSrc::from(src())).object_fit(ResizeMode::Contain)
}

/// The buttons, Page Up and Page Down, the rail and a scroll turn pages; the pages take the keyboard focus; the page in view stays while the zoom or the width changes.
#[component]
pub fn PdfViewer(props: PdfViewerProps, cx: Scope<PdfViewerEvent>) -> impl IntoElement {
    let labels = props.labels;
    let single = move || props.variant.get() == PdfViewerVariant::Single;
    let total = computed(move || props.pages.with(Vec::len));
    let none = computed(move || total.get() == 0);
    let empty = move || none.get();
    let ratio = move || shape(props.ratio.get(), A4);
    let turned = signal(props.value.get_untracked());
    let page = computed(move || turned.get().min(total.get().saturating_sub(1) as u32));
    let zoom = signal(FIT);
    let width = signal(0.0_f32);
    let sheet_width = move || (width.get() - EDGE.0 * 2.0).max(0.0) * zoom.get() as f32 / FIT as f32;
    let pitch = move || sheet_width() / ratio() + GAP.0;
    let (pane, across) = (element_ref(), element_ref());
    // How far the window's top is past that of the page in view, in pages; the last offset; the offset the viewer scrolls itself to.
    let (past, last, aim) = (stored(0.0_f32), stored(0.0_f32), stored(None::<f32>));
    let steer = move |animated: bool| {
        let (each, top) = (untracked(pitch), page.get_untracked() as f32 * untracked(pitch));
        // Between its top and its foot at the window's, a page shows whole or fills the window.
        let foot = top + each + GAP.0 - HEIGHT.0;
        let to = (top + past.get() * each).clamp(top.min(foot), top.max(foot));
        aim.replace(Some(to));
        pane.scroll_to(Point::new(px(0.0), px(to)), animated && !reduce_motion());
    };
    let (swing, shown) = (animated_value(0.0), animated_value(1.0));
    let turn = move |to: u32, animated: bool| {
        let before = page.get_untracked();
        turned.set(to);
        past.replace(0.0);
        if !untracked(single) {
            return steer(animated);
        }
        pane.scroll_to(Point::default(), false);
        if animated {
            swing.set(if to > before { space::S6.0 } else { -space::S6.0 });
            shown.set(0.0);
            animate(&swing, 0.0, motion::BASE, motion::OUT);
            animate(&shown, 1.0, motion::BASE, motion::OUT);
        }
    };
    let go = move |to: u32| {
        let to = to.min(total.get_untracked().saturating_sub(1) as u32);
        if to != page.get_untracked() {
            turn(to, true);
            cx.emit(PdfViewerEvent::Page(to));
        }
    };
    // An app that sets the page it was told of leaves the scroll alone.
    effect(move || {
        let to = props.value.get();
        if to != turned.get_untracked() {
            untracked(|| turn(to, false));
        }
    });
    // The page in view stays there as the pages come, as they grow and as they start to scroll.
    effect(move || {
        if !empty() && width.get() > 0.0 && pitch() > 0.0 && !single() {
            steer(false);
        }
    });
    // A page wider than the window shows its middle.
    effect(move || {
        let hidden = sheet_width() + EDGE.0 * 2.0 - width.get();
        across.scroll_to(Point::new(px(hidden.max(0.0) / 2.0), px(0.0)), false);
    });
    let counter = move |n: usize| fill(&word(labels, 0), &[("n", &n.to_string()), ("total", &total.get().to_string())]);
    let set_zoom = move |to: u32| zoom.set(to.clamp(ZOOM.0, ZOOM.1));
    let readout = |e: Text| typeset(e.number_of_lines(1), text::BODY).tabular_nums().text_center();
    let group = || view().flex_row().items_center().max_w(relative(1.0)).gap(button_gap());
    let here = move || if empty() { SharedString::default() } else { counter(page.get() as usize + 1) };
    let turner = move || {
        group()
            .child(tool(IconGlyph::ChevronLeft, labels, 1, move || page.get() == 0, move || go(page.get_untracked().saturating_sub(1))))
            .child(when(move || !word(labels, 0).is_empty(), move || readout(text(here)).flex_shrink(1.0).min_w(space::S16)))
            .child(tool(IconGlyph::ChevronRight, labels, 2, move || page.get() as usize + 1 >= total.get(), move || go(page.get_untracked() + 1)))
    };
    let zooms = move || (3..=5).any(|at| !word(labels, at).is_empty());
    let zoomer = move || {
        group()
            .child(tool(IconGlyph::Minus, labels, 4, move || empty() || zoom.get() <= ZOOM.0, move || set_zoom(zoom.get_untracked().saturating_sub(ZOOM.2))))
            .child(when(zooms, move || readout(text(move || SharedString::from(format!("{}%", zoom.get())))).min_w(space::S10)))
            .child(tool(IconGlyph::Plus, labels, 3, move || empty() || zoom.get() >= ZOOM.1, move || set_zoom(zoom.get_untracked() + ZOOM.2)))
            .child(tool(IconGlyph::Expand, labels, 5, move || empty() || zoom.get() == FIT, move || set_zoom(FIT)))
    };
    let toolbar = move || {
        view()
            .role(AccessibilityRole::Toolbar)
            .label(props.label)
            .flex_row()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(button_gap())
            .min_h(size::HEADER)
            .px(space::S2)
            .py(space::S1_5)
            .border_b(stroke::BORDER)
            .border_color(color::border)
            .child(turner())
            .child(zoomer())
    };
    let sheet = move |src: SharedString, i: usize| {
        let failed = signal(false);
        let picture = move || {
            let src = src.clone();
            drawn(move || src.clone()).absolute().inset(space::S0).fade_duration(duration(motion::BASE)).on_error(move |message: &str| {
                log::error!("page {} failed: {message}", i + 1);
                failed.set(true);
            })
        };
        let fault = move || {
            let mark = icon().glyph(IconGlyph::Alert).variant(IconVariant::Destructive);
            notice(mark, move || word(labels, 7), move || word(labels, 8)).absolute().inset(space::S0).bg(color::card)
        };
        view()
            .accessible(move || !failed.get())
            .role(move || if failed.get() { AccessibilityRole::None } else { AccessibilityRole::Image })
            .label(move || counter(i + 1))
            .relative()
            .w(move || px(sheet_width()))
            .aspect_ratio(ratio)
            .overflow_hidden()
            .rounded(radius::SM)
            .bg(light)
            .shadow(shadow::SM)
            .child(when(failed, fault).otherwise(picture))
    };
    let sideways = move |sheets: View| scroll().horizontal().element_ref(&across).scrollbar(false).child(sheets.items_center().min_w(relative(1.0)).gap(GAP).px(EDGE).py(GAP));
    let stack = move || sideways(view().child(each(props.pages, SharedString::clone, move |src, i| dynamic(move || sheet(src.get(), i.get())))));
    let one = move || {
        let current = dynamic(move || {
            let i = page.get() as usize;
            sheet(props.pages.with(|p| p.get(i).cloned().unwrap_or_default()), i)
        });
        view().min_h(HEIGHT).justify_center().bind_opacity(&shown).bind_transform(TransformKind::TranslateX, &swing).child(sideways(view().child(current)))
    };
    let scrolled = move |e: &ScrollEvent| {
        let (now, before, each) = (e.offset.y.0, last.replace(e.offset.y.0), untracked(pitch));
        if untracked(single) || total.get_untracked() == 0 {
            return;
        }
        // On the way to where the viewer scrolls itself, no page counts.
        if aim.get().is_some_and(|to| (to - now).abs() <= (to - before).abs()) {
            return;
        }
        aim.replace(None);
        let before = page.get_untracked();
        let here = in_view(now, e.size.height.0, each, total.get_untracked(), before as usize) as u32;
        past.replace(now / each - here as f32);
        if here != before {
            turned.set(here);
            cx.emit(PdfViewerEvent::Page(here));
        }
    };
    let window = scroll()
        .element_ref(&pane)
        .role(AccessibilityRole::Region)
        .label(props.label)
        .focusable(true)
        .focus_visible(ringed_inside)
        .size_full()
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .on_scroll(scrolled)
        .child(when(move || !empty(), move || when(single, one).otherwise(stack)));
    let thumb = move |src: ReadSignal<SharedString>, i: ReadSignal<usize>| {
        let here = move || page.get() as usize == i.get();
        let picture = state_transition(view())
            .w(THUMB)
            .aspect_ratio(ratio)
            .overflow_hidden()
            .rounded(radius::SM)
            .border(stroke::BORDER)
            .border_color(color::border)
            .bg(light)
            .group_hover(|s| s.border_color(color::muted_foreground))
            .style_when(here, |s| s.border_color(color::primary).ring(stroke::BORDER).ring_color(color::primary))
            .group_focus_visible(ringed)
            .child(drawn(move || src.get()).size_full());
        let number = typeset(text(move || SharedString::from((i.get() + 1).to_string())), text::CAPTION)
            .tabular_nums()
            .text_color(move || if here() { color::foreground() } else { color::muted_foreground() })
            .style_when(here, |s| s.font_weight(FontWeight(text::LABEL.weight)));
        nsh_base::button()
            .selected(here)
            .accessibility_label(move || Some(counter(i.get() + 1)).filter(|c| !c.is_empty()))
            .on_press(move || go(i.get_untracked() as u32))
            .group()
            .items_center()
            .gap(space::S1)
            .child(picture)
            .child(number)
    };
    let strip = element_ref();
    let strip_height = signal(0.0_f32);
    // The rail follows the page in view.
    effect(move || {
        let middle = (page.get() as f32 + 0.5) / total.get().max(1) as f32 * strip_height.get();
        strip.scroll_to(Point::new(px(0.0), px((middle - HEIGHT.0 / 2.0).max(0.0))), !reduce_motion());
    });
    let rail = move || {
        let thumbs = view()
            .items_center()
            .gap(space::S3)
            .py(space::S4)
            .on_layout(move |b: &Bounds<Points>| strip_height.set(b.size.height.0))
            .child(each(props.pages, SharedString::clone, thumb));
        scroll()
            .element_ref(&strip)
            .scrollbar(false)
            .role(AccessibilityRole::List)
            .label(Prop::bind(move || word(labels, 9)))
            .h_full()
            .w(THUMB + space::S4 * 2.0)
            .border_r(stroke::BORDER)
            .border_color(color::border)
            .child(thumbs)
    };
    let waiting = move || {
        view()
            .absolute()
            .inset(space::S0)
            .items_center()
            .justify_center()
            .gap(space::S3)
            .child(view().when(!reduce_motion(), |v| v.animate_spin()).child(icon().glyph(IconGlyph::Loader).variant(IconVariant::Muted)))
            .child(when(move || !word(labels, 6).is_empty(), move || typeset(text(move || word(labels, 6)), text::BODY).text_color(color::muted_foreground)))
    };
    look::card(view())
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .flex_shrink(1.0)
        .overflow_hidden()
        .on_key_down(move |e: &KeyEvent| match e.key.as_ref() {
            "PageDown" => go(page.get_untracked() + 1),
            "PageUp" => go(page.get_untracked().saturating_sub(1)),
            _ => {}
        })
        .child(when(move || (0..=5).any(|at| !word(labels, at).is_empty()), toolbar))
        .child(
            view()
                .flex_row()
                .h(HEIGHT)
                .child(when(move || is_desktop() && !single() && !empty(), rail))
                .child(view().relative().flex_1().h_full().bg(color::muted).child(window).child(when(empty, waiting))),
        )
}
