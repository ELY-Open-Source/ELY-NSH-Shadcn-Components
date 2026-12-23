//! 0250 FileBrowser: a folder's contents under its path, folders first, as rows with columns or as a grid of tiles.

use nsh_core::{FadingEdge, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::{animate, state_transition},
    styled::{
        file_list::{at_edge, boxed, dotted, extension, file_name, glyph, ringed_inside, shaded},
        file_upload::{bytes, piece, word},
        icon::{IconGlyph, IconVariant, icon},
        icon_button::icon_button,
        look::{named, raised, ringed, says},
        text::typeset,
    },
    tokens::{TypeStyle, color, motion, radius, shadow, size, space, stroke, text},
};

/// The view a [`FileBrowser`] opens in; `list` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FileBrowserVariant {
    /// Rows with columns; the details go under the name where the space is narrow.
    #[default]
    List,
    /// A grid of tiles.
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
    /// The files in the one shown, each its name, size in bytes, date and kind; missing cells stay empty, a file without a name is left out.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The texts, in order: the four column names split on `" | "`, the folder above, list view, grid view, an empty folder, the size units split on `" | "`; a button without its text is not shown, the switch needs both of its names.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The view it opens in; the user switches it.
    #[prop(default)]
    pub variant: Prop<FileBrowserVariant>,
}

/// What a [`FileBrowser`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FileBrowserEvent {
    /// A folder was pressed: its index in `folders`.
    #[args(index)]
    Enter(u32),
    /// A file was pressed: its index in `rows`.
    #[args(index)]
    Open(u32),
    /// A folder of the path was pressed, or the one above: how many folders of `path` are left.
    #[args(depth)]
    Navigate(u32),
}

/// A folder or a file of the listing.
#[derive(Debug, Clone, PartialEq)]
struct Entry {
    folder: bool,
    index: u32,
    name: SharedString,
    size: String,
    modified: String,
    kind: String,
}

impl Entry {
    /// Folder `name`, the `index`th.
    fn folder(index: usize, name: &SharedString) -> Self {
        Self { folder: true, index: index as u32, name: name.clone(), size: String::new(), modified: String::new(), kind: String::new() }
    }

    /// The `index`th file from its cells, its size in `units`.
    fn file(index: usize, cells: &[SharedString], units: &str) -> Self {
        let cell = |at: usize| cells.get(at).filter(|c| says(c)).cloned().unwrap_or_default();
        Self {
            folder: false,
            index: index as u32,
            name: cell(0),
            size: Some(cell(1)).filter(|c| c.bytes().all(|b| b.is_ascii_digit() || b == b'.')).and_then(|c| c.parse().ok()).map(|n| bytes(n, units)).unwrap_or_default(),
            modified: cell(2).to_string(),
            kind: cell(3).to_string(),
        }
    }

    /// What stands under the name, or is said after it.
    fn details(&self) -> SharedString {
        dotted([self.size.clone(), self.modified.clone(), self.kind.clone()])
    }
}

/// The narrowest a listing shows its columns in.
const COLUMNS: f32 = space::S16.0 * 8.0;

/// The narrowest a tile gets.
const TILE: f32 = space::S16.0 * 2.0;

/// The gap between tiles.
const GAP: Points = space::S3;

/// How many tiles go side by side before the first layout says: on desktop and on phones.
const ACROSS: (usize, usize) = (5, 2);

/// The widths of the size, date and kind columns.
const WIDTHS: [Points; 3] = [space::S16, px(space::S16.0 * 1.75), px(space::S16.0 * 1.75)];

/// A press, Return or Space opens an entry; the listing slides in from the side it lies on as the path changes.
#[component]
pub fn FileBrowser(props: FileBrowserProps, cx: Scope<FileBrowserEvent>) -> impl IntoElement {
    let word = move |at: usize| word(props.labels, at);
    let grid = signal(props.variant.get_untracked() == FileBrowserVariant::Grid);
    effect(move || grid.set(props.variant.get() == FileBrowserVariant::Grid));
    let depth = move || props.path.with(Vec::len);
    let width = signal(None::<f32>);
    let wide = computed(move || width.get().map_or(is_desktop(), |w| w >= COLUMNS));
    let across = computed(move || match width.get() {
        Some(width) => (((width + GAP.0) / (TILE + GAP.0)) as usize).max(1),
        None if is_desktop() => ACROSS.0,
        None => ACROSS.1,
    });
    let (slide, shown, last) = (animated_value(0.0), animated_value(1.0), stored(untracked(depth)));
    effect(move || {
        let (before, now) = (last.replace(depth()), depth());
        if before != now {
            slide.set(if now > before { space::S4.0 } else { -space::S4.0 });
            shown.set(0.0);
            animate(&slide, 0.0, motion::BASE, motion::OUT);
            animate(&shown, 1.0, motion::BASE, motion::OUT);
        }
    });
    let entries = computed(move || {
        let units = word(5);
        let folders = props.folders.with(|f| f.iter().enumerate().map(|(i, name)| Entry::folder(i, name)).collect::<Vec<_>>());
        let files = props.rows.with(|rows| rows.iter().enumerate().map(|(i, cells)| Entry::file(i, cells, &units)).collect::<Vec<_>>());
        [folders, files].concat().into_iter().filter(|e| says(&e.name)).collect::<Vec<_>>()
    });
    let count = computed(move || entries.with(Vec::len));
    let title = move |at: usize| piece(&word(0), at);
    let headed = computed(move || (0..=WIDTHS.len()).any(|at| !title(at).is_empty()));
    // A column without a name or a cell is not there.
    let kept = computed(move || {
        let cells: [fn(&Entry) -> &String; 3] = [|e| &e.size, |e| &e.modified, |e| &e.kind];
        let filled = entries.with(|all| cells.map(|of| all.iter().any(|e| !of(e).is_empty())));
        [0, 1, 2].map(|at| filled[at] || !title(at + 1).is_empty())
    });
    let keeps = move |at: usize| move || kept.with(|k| k[at]);
    let quiet = |e: Text, style: TypeStyle| typeset(e.number_of_lines(1), style).tabular_nums().text_color(color::muted_foreground);
    let crumb = move |part: ReadSignal<SharedString>, at: ReadSignal<usize>| {
        let here = move || at.get() + 1 == depth();
        let link = move || {
            nsh_base::link()
                .current(here)
                .disabled(Prop::bind(here))
                .accessibility_label(move || Some(part.get()))
                .on_press(move || cx.emit(FileBrowserEvent::Navigate(at.get_untracked() as u32 + 1)))
                .min_w(touch_min())
                .min_h(touch_min())
                .justify_center()
                .rounded(radius::SM)
                .text_color(move || if here() { color::foreground() } else { color::muted_foreground() })
                .hover(|s| s.text_color(color::foreground))
                .focus_visible(ringed)
                .child(typeset(text(part).number_of_lines(1), text::BODY).style_when(here, |s| s.font_weight(FontWeight(text::LABEL.weight))))
        };
        let step = move || {
            view()
                .flex_row()
                .items_center()
                .gap(space::S1_5)
                .child(when(move || at.get() > 0, || icon().glyph(IconGlyph::ChevronRight).variant(IconVariant::Muted).size(Size::Small)))
                .child(state_transition(link()))
        };
        named(move || part.get(), step)
    };
    let choice = move |as_grid: bool| {
        let on = move || grid.get() == as_grid;
        let side = touch_height(space::S8 - space::S1);
        let segment = nsh_base::radio()
            .checked(on)
            .accessibility_label(move || Some(word(if as_grid { 3 } else { 2 })))
            .on_change(move |_: &bool| grid.set(as_grid))
            .size(side)
            .items_center()
            .justify_center()
            .rounded(radius::MD)
            .border(stroke::BORDER)
            .border_color(AdaptiveColor::TRANSPARENT)
            .text_color(move || if on() { color::foreground() } else { color::muted_foreground() })
            .style_when(on, |s| s.bg(raised).shadow(shadow::SM))
            .hover(|s| s.text_color(color::foreground))
            .focus_visible(ringed)
            .child(icon().glyph(if as_grid { IconGlyph::Grid } else { IconGlyph::Menu }).size(Size::Small));
        state_transition(segment)
    };
    // A path longer than its room scrolls sideways, the folder shown in view.
    let trail = element_ref();
    let path = scroll()
        .horizontal()
        .element_ref(&trail)
        .scrollbar(false)
        .fading_edge_length(|| FadingEdge::both(space::S4))
        .role(AccessibilityRole::Navigation)
        .label(props.label)
        .flex_1()
        .on_layout(move |_: &Bounds<Points>| trail.scroll_to_end(false))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S1_5)
                .p(space::S1)
                .on_layout(move |_: &Bounds<Points>| trail.scroll_to_end(!reduce_motion()))
                .child(each(props.path, SharedString::clone, crumb)),
        );
    let up = move || {
        icon_button()
            .glyph(IconGlyph::ArrowLeft)
            .label(Prop::bind(move || word(1)))
            .size(Size::Small)
            .disabled(Prop::bind(move || depth() < 2))
            .on_press(move || cx.emit(FileBrowserEvent::Navigate(depth().saturating_sub(1) as u32)))
    };
    let switch = move || {
        nsh_base::radio_group()
            .accessibility_label(move || Some(props.label.get()))
            .flex_row()
            .p(space::S0_5)
            .rounded(radius::LG)
            .bg(color::muted)
            .child(choice(false))
            .child(choice(true))
    };
    let bar = view()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .child(named(move || word(1), move || at_edge(up())))
        .child(path)
        .child(when(move || !word(2).is_empty() && !word(3).is_empty(), switch));
    let press = move |entry: ReadSignal<Entry>| {
        nsh_base::button()
            .accessibility_label(move || Some(entry.with(|e| e.name.clone())))
            .accessibility_description(move || entry.with(Entry::details))
            .on_press(move || {
                entry.with_untracked(|e| cx.emit(if e.folder { FileBrowserEvent::Enter(e.index) } else { FileBrowserEvent::Open(e.index) }));
            })
    };
    let mark = move |entry: ReadSignal<Entry>, size: Size| {
        icon()
            .glyph(Prop::bind(move || entry.with(|e| if e.folder { IconGlyph::Folder } else { glyph(&e.name) })))
            .variant(Prop::bind(move || if entry.with(|e| e.folder) { IconVariant::Current } else { IconVariant::Muted }))
            .size(size)
    };
    let name = move |entry: ReadSignal<Entry>| file_name(move || entry.with(|e| e.name.clone()), text::BODY);
    let part = |entry: ReadSignal<Entry>, of: fn(&Entry) -> String| text(move || SharedString::from(entry.with(of)));
    let row = move |entry: ReadSignal<Entry>, index: ReadSignal<usize>| {
        let columns = move || {
            view()
                .flex_1()
                .flex_row()
                .items_center()
                .gap(space::S4)
                .child(name(entry).flex_1())
                .child(when(keeps(0), move || quiet(part(entry, |e| e.size.clone()), text::BODY).w(WIDTHS[0]).text_right()))
                .child(when(keeps(1), move || quiet(part(entry, |e| e.modified.clone()), text::BODY).w(WIDTHS[1])))
                .child(when(keeps(2), move || quiet(part(entry, |e| e.kind.clone()), text::BODY).w(WIDTHS[2])))
        };
        let lines = move || {
            let details = move || entry.with(Entry::details);
            view().flex_1().py(space::S2).child(name(entry)).child(when(move || !details().is_empty(), move || quiet(text(details), text::CAPTION)))
        };
        state_transition(press(entry))
            .flex_row()
            .items_center()
            .gap(space::S3)
            .min_h(touch_height(space::S10))
            .px(space::S3)
            .border_b(move || if index.get() + 1 < count.get() { stroke::BORDER } else { space::S0 })
            .border_color(color::border)
            .hover(shaded)
            .focus_visible(ringed_inside)
            .child(mark(entry, Size::Small))
            .child(when(wide, columns).otherwise(lines))
    };
    let tile = move |entry: ReadSignal<Entry>, _: ReadSignal<usize>| {
        let cover = view()
            .aspect_ratio(4.0 / 3.0)
            .items_center()
            .justify_center()
            .gap(space::S1)
            .rounded(radius::MD)
            .bg(color::muted)
            .child(mark(entry, Size::Large))
            .child(when(
                move || entry.with(|e| !e.folder && !extension(&e.name).is_empty()),
                move || quiet(part(entry, |e| extension(&e.name)), text::CAPTION),
            ));
        let words = view()
            .px(space::S0_5)
            .child(name(entry))
            .child(when(move || entry.with(|e| !e.size.is_empty()), move || quiet(part(entry, |e| e.size.clone()), text::CAPTION)));
        let tile = state_transition(press(entry))
            .flex_1()
            .gap(space::S2)
            .p(space::S2)
            .rounded(radius::LG)
            .border(stroke::BORDER)
            .border_color(color::border)
            .hover(shaded)
            .focus_visible(ringed)
            .child(cover)
            .child(words);
        view().role(AccessibilityRole::Cell).child(tile)
    };
    let key = |e: &Entry| (e.folder, e.name.clone());
    let rows = move || {
        let head = move || {
            let name = move |at: usize| quiet(text(move || title(at)), TypeStyle { weight: text::LABEL.weight, ..text::CAPTION });
            view()
                .flex_row()
                .items_center()
                .gap(space::S4)
                .h(space::S8)
                .pl(space::S3 * 2.0 + size::ICON_SMALL)
                .pr(space::S3)
                .border_b(stroke::BORDER)
                .border_color(color::border)
                .style_with(shaded)
                .child(name(0).flex_1())
                .child(when(keeps(0), move || name(1).w(WIDTHS[0]).text_right()))
                .child(when(keeps(1), move || name(2).w(WIDTHS[1])))
                .child(when(keeps(2), move || name(3).w(WIDTHS[2])))
        };
        boxed(view().child(when(move || wide.get() && headed.get(), head)).child(view().role(AccessibilityRole::List).label(props.label).child(each(entries, key, row))))
    };
    let lines = computed(move || entries.with(|e| e.chunks(across.get()).map(<[Entry]>::to_vec).collect::<Vec<_>>()));
    let line = move |line: ReadSignal<Vec<Entry>>, _: ReadSignal<usize>| {
        view().role(AccessibilityRole::Row).grid().grid_cols(move || across.get() as u16).gap(GAP).child(each(line, key, tile))
    };
    let tiles = move || view().role(AccessibilityRole::Grid).label(props.label).gap(GAP).child(each(lines, |_| (), line));
    let blank = move || {
        boxed(
            view()
                .items_center()
                .gap(space::S2)
                .px(space::S4)
                .py(space::S12)
                .child(icon().glyph(IconGlyph::Folder).variant(IconVariant::Muted).size(Size::Large))
                .child(when(move || !word(4).is_empty(), move || typeset(text(move || word(4)), text::BODY).text_center().text_color(color::muted_foreground))),
        )
    };
    let listing = dynamic(move || match (count.get() == 0, grid.get()) {
        (true, _) => blank(),
        (false, true) => tiles(),
        (false, false) => rows(),
    });
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .gap(space::S3)
        .text_color(color::foreground)
        .on_layout(move |b: &Bounds<Points>| width.set(Some(b.size.width.0)))
        .child(bar)
        .child(view().bind_transform(TransformKind::TranslateX, &slide).bind_opacity(&shown).child(listing))
}
