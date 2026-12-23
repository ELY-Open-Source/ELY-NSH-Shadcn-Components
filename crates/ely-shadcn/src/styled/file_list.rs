//! 0247 FileList: files under their count and total size, each row with its size and date, opened by a press and deleted by its button.

use nsh_core::{EllipsizeMode, element::StyleRefinement, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::state_transition,
    styled::{
        empty_state::empty_state,
        file_upload::{bytes, total, word},
        icon::{IconGlyph, IconVariant, icon},
        icon_button::{IconButtonVariant, icon_button},
        look::{named, says},
        text::typeset,
    },
    tokens::{TypeStyle, color, opacity, radius, size, space, stroke, text},
};

/// The look of a [`FileList`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FileListVariant {
    /// Name, size and date in columns; the name over the rest where the space is narrow.
    #[default]
    Default,
    /// The name over the size and date everywhere.
    Compact,
}

/// The props of [`FileList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FileListProps {
    /// What screen readers call the list.
    pub label: Prop<SharedString>,
    /// The files' names.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each file's size in bytes, in the same order; one that is missing or no size shows none and is not in the total.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// When each file last changed, as written, in the same order.
    #[prop(default)]
    pub modified: Prop<Vec<SharedString>>,
    /// The texts, in order: open (`{name}`), delete (`{name}`), the title and the line of an empty list, the count (`{n}`), the size units split on `" | "`; rows without the first do not open, those without the second have no delete button.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FileListVariant>,
}

/// What a [`FileList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FileListEvent {
    /// A file was pressed: its index.
    #[args(index)]
    Open(u32),
    /// A file's delete button was pressed: its index.
    #[args(index)]
    Remove(u32),
}

/// What a file holds, by its extension; in the order the kinds are named in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileKind {
    Image,
    Text,
    Audio,
    Video,
    Pdf,
}

/// The extensions of each kind.
const KINDS: [(FileKind, &[&str]); 5] = [
    (FileKind::Image, &["PNG", "JPG", "JPEG", "GIF", "WEBP", "AVIF", "SVG"]),
    (
        FileKind::Text,
        &["TXT", "TOML", "JSON", "MD", "LOG", "CSV", "YAML", "YML", "HTML", "CSS", "JS", "JSX", "TS", "TSX", "RS", "GO", "PY", "SH", "SQL", "XML"],
    ),
    (FileKind::Audio, &["WAV", "MP3", "OGG", "FLAC", "M4A"]),
    (FileKind::Video, &["MP4", "WEBM", "MOV"]),
    (FileKind::Pdf, &["PDF"]),
];

/// The longest extension worth showing on its own.
const EXTENSION: usize = 5;

/// The narrowest a list shows its columns in.
const COLUMNS: f32 = space::S16.0 * 7.0;

/// The extension of `file` in capitals; none for a name without one.
pub(crate) fn extension(file: &str) -> String {
    match file.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && ext.len() <= EXTENSION => ext.to_ascii_uppercase(),
        _ => String::new(),
    }
}

/// What `file` holds; none for an extension no kind has.
pub(crate) fn kind(file: &str) -> Option<FileKind> {
    let ext = extension(file);
    KINDS.iter().find(|(_, list)| list.contains(&ext.as_str())).map(|(kind, _)| *kind)
}

/// The glyph beside the name of `file`.
pub(crate) fn glyph(file: &str) -> IconGlyph {
    match kind(file) {
        Some(FileKind::Image) => IconGlyph::Image,
        Some(FileKind::Audio) => IconGlyph::Volume,
        _ => IconGlyph::File,
    }
}

/// A file's name on one line, cut in its middle so that the extension stays.
pub(crate) fn file_name(name: impl IntoReactive<SharedString>, style: TypeStyle) -> Text {
    typeset(text(name).number_of_lines(1).text_overflow(EllipsizeMode::Middle), style).flex_shrink(1.0).min_w(space::S0)
}

/// The parts that say something, with a dot between them.
pub(crate) fn dotted(parts: impl IntoIterator<Item = String>) -> SharedString {
    parts.into_iter().filter(|p| says(p)).collect::<Vec<_>>().join(" · ").into()
}

/// Rows of files in one border.
pub(crate) fn boxed(rows: impl IntoElement) -> View {
    view().overflow_hidden().rounded(radius::LG).border(stroke::BORDER).border_color(color::border).child(rows)
}

/// The gap between small icon buttons side by side: on touch screens each reaches 44 pt without the other.
pub(crate) fn button_gap() -> Points {
    if is_desktop() { space::S1 } else { size::TOUCH_MIN - size::CONTROL_SMALL }
}

/// A small icon button at the left edge of its container, moved in on touch screens so that all it reaches is on the screen.
pub(crate) fn at_edge(button: impl IntoElement) -> View {
    view().pl(touch_slop(nsh_core::Size::new(size::CONTROL_SMALL, size::CONTROL_SMALL)).left).child(button)
}

/// A row under a pointer, light enough for its buttons to shade on it.
pub(crate) fn shaded(style: StyleRefinement) -> StyleRefinement {
    style.bg(|| color::muted().opacity(opacity::RING))
}

/// The keyboard focus of a target in a clipped box: a ring inside its edges.
pub(crate) fn ringed_inside(style: StyleRefinement) -> StyleRefinement {
    style.inset_ring(stroke::LINE).inset_ring_color(color::ring)
}

/// A row's icon and words side by side, as high as a finger needs.
fn lined<E: Styled>(element: E) -> E {
    element.flex_1().flex_row().items_center().gap(space::S3).min_h(touch_height(space::S10)).pl(space::S3).pr(space::S1_5)
}

/// Rows a press, Return or Space opens, each with its delete button beside it.
#[component]
pub fn FileList(props: FileListProps, cx: Scope<FileListEvent>) -> impl IntoElement {
    let word = move |at: usize| word(props.labels, at);
    let of = move |at: usize, file: ReadSignal<SharedString>| SharedString::from(word(at).replace("{name}", &file.get()));
    let count = move || props.files.with(Vec::len);
    let shown = move |n: f64| bytes(n, &word(5));
    let size_of = move |i: usize| props.sizes.with(|s| s.get(i).copied()).map(shown).unwrap_or_default();
    let changed = move |i: usize| props.modified.with(|m| m.get(i).filter(|w| says(w)).map(ToString::to_string).unwrap_or_default());
    let sum = computed(move || SharedString::from(props.sizes.with(|s| total(s, count())).map(shown).unwrap_or_default()));
    let weighed = move || sum.with(|s| !s.is_empty());
    let dated = computed(move || props.modified.with(|m| m.iter().take(count()).any(|w| says(w))));
    let width = signal(if is_desktop() { f32::MAX } else { 0.0 });
    let stacked = computed(move || props.variant.get() == FileListVariant::Compact || width.get() < COLUMNS);
    let quiet = |e: Text, style: TypeStyle| typeset(e.number_of_lines(1), style).tabular_nums().text_color(color::muted_foreground);
    let row = move |file: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let details = move || dotted([size_of(index.get()), changed(index.get())]);
        let date = move || quiet(text(move || SharedString::from(changed(index.get()))), text::BODY).w(space::S16 * 2.0).text_right();
        let columns = move || {
            view()
                .flex_1()
                .flex_row()
                .items_center()
                .gap(space::S4)
                .child(file_name(file, text::BODY).flex_1())
                .child(when(weighed, move || quiet(text(move || SharedString::from(size_of(index.get()))), text::BODY).w(space::S16).text_right()))
                .child(when(dated, date))
        };
        let lines = move || {
            view()
                .flex_1()
                .py(space::S2)
                .child(file_name(file, text::BODY))
                .child(when(move || !details().is_empty(), move || quiet(text(details), text::CAPTION)))
        };
        let mark = move || icon().glyph(Prop::bind(move || file.with(|f| glyph(f)))).variant(IconVariant::Muted).size(Size::Small);
        let words = move || when(stacked, lines).otherwise(columns);
        let open = move || {
            let target = nsh_base::button()
                .accessibility_label(move || Some(of(0, file)))
                .accessibility_description(details)
                .on_press(move || cx.emit(FileListEvent::Open(index.get_untracked() as u32)))
                .focus_visible(ringed_inside);
            lined(target).child(mark()).child(words())
        };
        let closed = move || lined(view()).child(mark()).child(words());
        let delete = move || {
            icon_button()
                .glyph(IconGlyph::Trash)
                .label(Prop::bind(move || of(1, file)))
                .variant(IconButtonVariant::Ghost)
                .size(Size::Small)
                .on_press(move || cx.emit(FileListEvent::Remove(index.get_untracked() as u32)))
        };
        state_transition(view())
            .flex_row()
            .items_center()
            .gap(space::S1_5)
            .pr(space::S1_5)
            .border_b(move || if index.get() + 1 < count() { stroke::BORDER } else { space::S0 })
            .border_color(color::border)
            .hover(shaded)
            .child(when(move || says(&of(0, file)), open).otherwise(closed))
            .child(named(move || of(1, file), delete))
    };
    let full = move || {
        let counted = move || text(move || SharedString::from(word(4).replace("{n}", &count().to_string())));
        let head = move || {
            view()
                .flex_row()
                .justify_between()
                .gap(space::S4)
                .style_when(move || word(4).is_empty(), |s| s.justify_end())
                .child(when(move || !word(4).is_empty(), move || typeset(counted().number_of_lines(1), text::LABEL).flex_shrink(1.0).tabular_nums()))
                .child(when(weighed, move || quiet(text(sum), text::BODY).flex_shrink(1.0).max_w(relative(0.5))))
        };
        view().gap(space::S3).child(when(move || !word(4).is_empty() || weighed(), head)).child(boxed(each(props.files, SharedString::clone, row)))
    };
    let empty = move || empty_state().title(Prop::bind(move || word(2))).body(Prop::bind(move || word(3)));
    view()
        .role(AccessibilityRole::List)
        .label(props.label)
        .text_color(color::foreground)
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .child(when(move || count() > 0, full).otherwise(empty))
}
