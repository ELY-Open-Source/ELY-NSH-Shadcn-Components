//! 0247 FileList: files under their count and total size, each tagged with its extension; rows slide in on a stagger, the hovered row lights a vermilion rule, an empty folder shows its plate (reference image 5 log rows, image 1 part tags).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        empty_state::{EmptyStateVariant, empty_state},
        file_upload::{bytes, units},
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`FileList`]; `table` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FileListVariant {
    /// Name, size and date in columns on desktop; stacked on phones.
    #[default]
    Table,
    /// Name over size and date everywhere.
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
    /// Each file's size in bytes.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// When each file last changed, as written.
    #[prop(default)]
    pub modified: Prop<Vec<SharedString>>,
    /// Open (`{name}`), remove (`{name}`), the empty title, the empty body, the count (`{n}`) and the size units, in that order.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FileListVariant>,
}

/// What a [`FileList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FileListEvent {
    /// A file was opened.
    #[args(index)]
    Open(u32),
    /// A file was taken off.
    #[args(index)]
    Remove(u32),
}

/// The extension of `file` in capitals, at most four letters; none for a name without one.
pub(crate) fn extension(file: &str) -> String {
    match file.rsplit_once('.') {
        Some((_, ext)) => ext.chars().take(4).collect::<String>().to_uppercase(),
        None => String::new(),
    }
}

/// Rows a press or Enter opens, each with a remove key beside it.
#[component]
pub fn FileList(props: FileListProps, cx: Scope<FileListEvent>) -> impl IntoElement {
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let stacked = move || props.variant.get() == FileListVariant::Compact || !is_desktop();
    let count = move || props.files.with(Vec::len);
    let shown = move |n: f64| props.labels.with(|l| bytes(n, &units(l, 5)));
    let total = move || props.sizes.with(|s| s.iter().sum::<f64>());
    let head = view()
        .flex_row()
        .justify_between()
        .items_end()
        .pb(space::S2)
        .border_b(stroke::BORDER)
        .border_color(color::foreground)
        .child(typeset(text(move || SharedString::from(name(4).replace("{n}", &count().to_string()))), text::LABEL).text_color(color::foreground))
        .child(typeset(text(move || SharedString::from(shown(total()))), text::LABEL).text_color(color::muted_foreground));
    let rows = dynamic(move || {
        view().children((0..count()).map(move |i| {
            let file = move || props.files.with(|f| f.get(i).cloned().unwrap_or_default());
            let when_changed = move || props.modified.with(|m| m.get(i).cloned().unwrap_or_default());
            let size = move || SharedString::from(shown(props.sizes.with(|s| s.get(i).copied().unwrap_or_default())));
            let (slide, rule) = (animated_value(-space::S3.0), animated_value(0.0));
            animate(&slide, 0.0, motion::BASE + motion::FAST * i as f32, motion::OUT);
            let hovered = signal(false);
            effect(move || animate(&rule, if hovered.get() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
            let tag = view()
                .w(space::S10)
                .h(space::S6)
                .items_center()
                .justify_center()
                .border(stroke::BORDER)
                .border_color(color::foreground)
                .rounded(radius::MD)
                .child(typeset(text(extension(&file())), text::CAPTION).text_color(color::foreground));
            let meta = view()
                .flex_row()
                .gap(space::S3)
                .child(typeset(text(size()), text::CAPTION).text_color(color::muted_foreground).min_w(space::S16).text_right().style_when(move || stacked(), |s| s.min_w(space::S0).text_left()))
                .child(typeset(text(when_changed()), text::CAPTION).text_color(color::muted_foreground));
            let open = state_transition(nsh_base::button())
                .accessibility_label(move || Some(SharedString::from(name(0).replace("{name}", &file()))))
                .on_press(move || cx.emit(FileListEvent::Open(i as u32)))
                .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
                .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
                .flex_1()
                .flex_row()
                .items_center()
                .gap(space::S3)
                .min_h(touch_height(space::S12))
                .px(space::S2)
                .hover(|s| s.bg(color::muted))
                .focus_visible(|s| s.bg(color::muted))
                .child(tag)
                .child(
                    view()
                        .flex_1()
                        .gap(space::S1)
                        .style_when(move || !stacked(), |s| s.flex_row().items_center().gap(space::S3))
                        .child(typeset(text(file()), text::LABEL).flex_1().number_of_lines(1).text_color(color::foreground))
                        .child(meta),
                );
            view()
                .relative()
                .flex_row()
                .items_center()
                .bind_transform(TransformKind::TranslateX, &slide)
                .border_b(stroke::BORDER)
                .border_color(color::border)
                .child(view().absolute().left(space::S0).top(space::S0).bottom(space::S0).w(stroke::BORDER * 2.0).bg(color::primary).origin_top().bind_transform(TransformKind::ScaleY, &rule))
                .child(open)
                .child(
                    icon_button()
                        .glyph(IconGlyph::Trash)
                        .label(Prop::bind(move || SharedString::from(name(1).replace("{name}", &file()))))
                        .variant(IconButtonVariant::Quiet)
                        .size(Size::Small)
                        .on_press(move || cx.emit(FileListEvent::Remove(i as u32))),
                )
        }).collect::<Vec<_>>())
    });
    let empty = empty_state().title(Prop::bind(move || name(2))).body(Prop::bind(move || name(3))).variant(EmptyStateVariant::Inline);
    view()
        .accessible(true)
        .role(AccessibilityRole::List)
        .label(props.label)
        .gap(space::S1)
        .child(head)
        .child(rows)
        .child(view().style_when(move || count() > 0, |s| s.hidden()).child(empty))
}
