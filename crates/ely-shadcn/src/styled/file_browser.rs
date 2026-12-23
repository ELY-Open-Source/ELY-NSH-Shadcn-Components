//! 0250 FileBrowser: a folder's contents under its path; the listing slides in from the side it came from, folders sit before files, a toggle swaps ruled columns for a grid of sheets (reference image 5 log columns, image 1 part plates, image 2 key rows).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        file_list::extension,
        file_upload::{bytes, units},
        icon::{IconGlyph, IconVariant, icon},
        icon_button::{IconButtonVariant, icon_button},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look a [`FileBrowser`] opens in; `list` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FileBrowserVariant {
    /// Ruled rows with columns.
    #[default]
    List,
    /// A grid of sheets.
    Grid,
}

/// The props of [`FileBrowser`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FileBrowserProps {
    /// What screen readers call the browser.
    pub label: Prop<SharedString>,
    /// The folders from the top down to the one shown.
    #[prop(default)]
    pub path: Prop<Vec<SharedString>>,
    /// The folders in the one shown.
    #[prop(default)]
    pub folders: Prop<Vec<SharedString>>,
    /// The files in the one shown: name, size in bytes, when it changed, kind.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The column names (split on `" | "`), up, list view, grid view, the empty line and the size units, in that order.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look it opens in.
    #[prop(default)]
    pub variant: Prop<FileBrowserVariant>,
}

/// What a [`FileBrowser`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FileBrowserEvent {
    /// A folder was opened.
    #[args(index)]
    Enter(u32),
    /// A file was opened.
    #[args(index)]
    Open(u32),
    /// The path was cut back to this many folders below the top.
    #[args(depth)]
    Navigate(u32),
}

/// Sheets per row in the grid: desktop, phone.
const COLUMNS: (usize, usize) = (4, 2);

/// Folders and files a press or Enter opens; the path's parts and the up key climb back.
#[component]
pub fn FileBrowser(props: FileBrowserProps, cx: Scope<FileBrowserEvent>) -> impl IntoElement {
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let column = move |i: usize| SharedString::from(name(0).split(" | ").nth(i).unwrap_or_default().to_string());
    let grid = signal(props.variant.get_untracked() == FileBrowserVariant::Grid);
    effect(move || grid.set(props.variant.get() == FileBrowserVariant::Grid));
    let depth = move || props.path.with(Vec::len);
    let cell = move |r: usize, c: usize| props.rows.with(|rows| rows.get(r).and_then(|row| row.get(c)).cloned().unwrap_or_default());
    let size = move |r: usize| SharedString::from(props.labels.with(|l| bytes(cell(r, 1).parse::<f64>().unwrap_or_default(), &units(l, 5))));
    let (slide, shown) = (animated_value(0.0), animated_value(1.0));
    let last = signal(depth());
    effect(move || {
        let now = depth();
        let from = if now >= last.get_untracked() { space::S8.0 } else { -space::S8.0 };
        last.set(now);
        slide.set(from);
        shown.set(0.0);
        animate(&slide, 0.0, motion::BASE, motion::OUT);
        animate(&shown, 1.0, motion::BASE, motion::OUT);
    });
    let crumbs = dynamic(move || {
        view().flex_row().flex_wrap().items_center().flex_1().children((0..depth()).map(move |d| {
            let part = props.path.with(|p| p.get(d).cloned().unwrap_or_default());
            let here = d + 1 == depth();
            view()
                .flex_row()
                .items_center()
                .child(typeset(text("/"), text::LABEL).text_color(color::muted_foreground).px(space::S1))
                .child(
                    state_transition(nsh_base::button())
                        .accessibility_label(Some(part.clone()))
                        .disabled(here)
                        .on_press(move || cx.emit(FileBrowserEvent::Navigate(d as u32 + 1)))
                        .px(space::S1)
                        .min_h(touch_height(space::S8))
                        .justify_center()
                        .rounded(radius::MD)
                        .hover(|s| s.bg(color::muted))
                        .focus_visible(|s| s.bg(color::muted))
                        .child(typeset(text(part), text::LABEL).text_color(if here { color::primary } else { color::foreground })),
                )
        }).collect::<Vec<_>>())
    });
    let view_key = move |as_grid: bool| {
        icon_button()
            .glyph(if as_grid { IconGlyph::Grid } else { IconGlyph::Menu })
            .label(Prop::bind(move || name(if as_grid { 3 } else { 2 })))
            .variant(Prop::bind(move || if grid.get() == as_grid { IconButtonVariant::Primary } else { IconButtonVariant::Ghost }))
            .size(Size::Small)
            .on_press(move || grid.set(as_grid))
    };
    let bar = view()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .pb(space::S2)
        .border_b(stroke::BORDER)
        .border_color(color::foreground)
        .child(icon_button().glyph(IconGlyph::ChevronUp).label(Prop::bind(move || name(1))).variant(IconButtonVariant::Outline).size(Size::Small).disabled(Prop::bind(move || depth() < 2)).on_press(move || cx.emit(FileBrowserEvent::Navigate(depth().saturating_sub(1) as u32))))
        .child(crumbs)
        .child(view_key(false))
        .child(view_key(true));
    let entries = move || props.folders.with(Vec::len) + props.rows.with(Vec::len);
    let entry = move |k: usize| {
        let folders = props.folders.with(Vec::len);
        let folder = k < folders;
        let r = k.saturating_sub(folders);
        let title = if folder { props.folders.with(|f| f.get(k).cloned().unwrap_or_default()) } else { cell(r, 0) };
        let press = move || if folder { cx.emit(FileBrowserEvent::Enter(k as u32)) } else { cx.emit(FileBrowserEvent::Open(r as u32)) };
        let glyph = icon().glyph(if folder { IconGlyph::Folder } else { IconGlyph::File }).variant(if folder { IconVariant::Primary } else { IconVariant::Muted }).size(Size::Small);
        let detail = move |c: usize| typeset(text(if folder || c == 0 { SharedString::default() } else if c == 1 { size(r) } else { cell(r, c) }), text::CAPTION).text_color(color::muted_foreground).flex_1().number_of_lines(1);
        let stamp = view()
            .w_full()
            .aspect_ratio(1.0)
            .items_center()
            .justify_center()
            .gap(space::S1)
            .border(stroke::BORDER)
            .border_color(color::border)
            .bg(color::muted)
            .child(icon().glyph(if folder { IconGlyph::Folder } else { IconGlyph::File }).variant(if folder { IconVariant::Primary } else { IconVariant::Current }).size(Size::Large))
            .child(typeset(text(if folder { String::new() } else { extension(&title) }), text::CAPTION).text_color(color::muted_foreground));
        state_transition(nsh_base::button())
            .accessibility_label(Some(title.clone()))
            .on_press(press)
            .rounded(radius::MD)
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.bg(color::muted).border_color(color::ring))
            .style_when(move || !grid.get(), |s| s.flex_row().items_center().gap(space::S2).px(space::S2).min_h(touch_height(space::S10)).border_b(stroke::BORDER).border_color(color::border))
            .style_when(move || grid.get(), |s| s.gap(space::S1).p(space::S1).basis(relative(1.0 / if is_desktop() { COLUMNS.0 } else { COLUMNS.1 } as f32)))
            .child(view().style_when(move || grid.get(), |s| s.hidden()).child(glyph))
            .child(view().w_full().style_when(move || !grid.get(), |s| s.hidden()).child(stamp))
            .child(typeset(text(title), text::LABEL).number_of_lines(1).text_color(color::foreground).style_when(move || !grid.get(), |s| s.basis(relative(0.4))))
            .child(view().flex_1().flex_row().gap(space::S2).style_when(move || grid.get() || !is_desktop(), |s| s.hidden()).child(detail(1)).child(detail(2)).child(detail(3)))
    };
    let header = view()
        .flex_row()
        .gap(space::S2)
        .px(space::S2)
        .pl(space::S2 + space::S6)
        .py(space::S1)
        .style_when(move || grid.get() || !is_desktop(), |s| s.hidden())
        .child(typeset(text(move || column(0)), text::CAPTION).text_color(color::muted_foreground).basis(relative(0.4)))
        .child(view().flex_1().flex_row().gap(space::S2).children((1..4).map(move |c| typeset(text(move || column(c)), text::CAPTION).text_color(color::muted_foreground).flex_1()).collect::<Vec<_>>()));
    let listing = dynamic(move || {
        view()
            .style_when(move || grid.get(), |s| s.flex_row().flex_wrap())
            .children((0..entries()).map(entry).collect::<Vec<_>>())
    });
    let empty = view()
        .items_center()
        .justify_center()
        .py(space::S12)
        .style_when(move || entries() > 0, |s| s.hidden())
        .child(typeset(text(move || name(4)), text::BODY).text_color(color::muted_foreground));
    view()
        .accessible(true)
        .role(AccessibilityRole::Grid)
        .label(props.label)
        .gap(space::S1)
        .child(bar)
        .child(header)
        .child(view().bind_transform(TransformKind::TranslateX, &slide).bind_opacity(&shown).child(listing).child(empty))
}
