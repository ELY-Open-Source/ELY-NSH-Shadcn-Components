//! 0251 FilePreview: one file shown by its kind; a picture in its frame, text under a line-number gutter whose lines print in on a stagger, a muted looping clip, other kinds as a stamped plate (reference image 5 log gutter, image 10 photo plates, image 9 hatched fields).

use nsh_core::{PointerEvents, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        button::{ButtonVariant, button},
        file_list::extension,
        image::{ImageVariant, image},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`FilePreview`]; `pane` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FilePreviewVariant {
    /// In a bordered pane under an ink title bar.
    #[default]
    Pane,
    /// Bare, the title under the file.
    Plate,
}

/// The props of [`FilePreview`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FilePreviewProps {
    /// What screen readers call the pane.
    pub label: Prop<SharedString>,
    /// The file's name; its extension picks the kind.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Where a picture or clip loads from.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// A text file's contents.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The kind names (split on `" | "`: image, text, audio, video, PDF), the title and body for other files, and the download key, in that order.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FilePreviewVariant>,
}

/// What a [`FilePreview`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FilePreviewEvent {
    /// The download key was pressed.
    Download,
}

/// Kinds by extension: image, text, audio, video, PDF; any other is none.
const KINDS: [&[&str]; 5] = [
    &["PNG", "JPG", "JPEG", "GIF", "WEBP", "SVG"],
    &["TXT", "TOML", "JSON", "MD", "LOG", "CSV", "YAML", "YML"],
    &["WAV", "MP3", "OGG", "FLAC", "M4A"],
    &["MP4", "WEBM", "MOV"],
    &["PDF"],
];

/// Lines past this print at once.
const STAGGER: usize = 24;

/// The kind of `file` as an index into [`KINDS`].
fn kind(file: &str) -> Option<usize> {
    let ext = extension(file);
    KINDS.iter().position(|k| k.contains(&ext.as_str()))
}

/// The file by its kind, with its download key.
#[component]
pub fn FilePreview(props: FilePreviewProps, cx: Scope<FilePreviewEvent>) -> impl IntoElement {
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let plate = move || props.variant.get() == FilePreviewVariant::Plate;
    let sort = move || props.name.with(|n| kind(n));
    let kind_name = move || SharedString::from(sort().and_then(|k| name(0).split(" | ").nth(k).map(str::to_string)).unwrap_or_else(|| extension(&props.name.get())));
    let title = view()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .px(space::S3)
        .py(space::S2)
        .bg(color::card)
        .style_when(move || plate(), |s| s.bg(AdaptiveColor::TRANSPARENT).px(space::S0))
        .child(typeset(text(props.name), text::LABEL).flex_1().number_of_lines(1).text_color(move || if plate() { color::foreground() } else { color::card_foreground() }))
        .child(view().px(space::S1).border(stroke::BORDER).rounded(radius::MD).border_color(color::primary).child(typeset(text(kind_name), text::CAPTION).text_color(color::primary)))
        .child(button().label(Prop::bind(move || name(3))).variant(Prop::bind(move || if plate() { ButtonVariant::Outline } else { ButtonVariant::Default })).size(Size::Small).on_press(move || cx.emit(FilePreviewEvent::Download)));
    let lines = dynamic(move || {
        let body = props.text.get();
        let rows: Vec<String> = body.lines().map(str::to_string).collect();
        let gutter = rows.len().to_string().len();
        view().py(space::S2).children(rows.into_iter().enumerate().map(move |(i, line)| {
            let ink = animated_value(0.0);
            animate(&ink, 1.0, motion::FAST + motion::FAST * i.min(STAGGER) as f32 / 2.0, motion::LINEAR);
            view()
                .flex_row()
                .gap(space::S3)
                .bind_opacity(&ink)
                .child(typeset(text(format!("{:>gutter$}", i + 1)), text::BODY).text_color(color::muted_foreground).pr(space::S2).border_r(stroke::BORDER).border_color(color::border))
                .child(typeset(text(line), text::BODY).flex_1().text_color(color::foreground))
        }).collect::<Vec<_>>())
    });
    let stamp = view()
        .relative()
        .w_full()
        .aspect_ratio(16.0 / 9.0)
        .items_center()
        .justify_center()
        .gap(space::S2)
        .p(space::S4)
        .overflow_hidden()
        .child(view().absolute().inset(space::S0).pointer_events(PointerEvents::None).child(view().absolute().inset(space::S0).bg(color::muted)))
        .child(view().px(space::S4).py(space::S2).bg(color::background).border(stroke::BORDER).border_color(color::foreground).child(typeset(text(move || SharedString::from(extension(&props.name.get()))), text::STAT).text_color(color::foreground)))
        .child(view().items_center().gap(space::S1).px(space::S3).py(space::S2).bg(color::background).style_when(move || sort().is_some(), |s| s.hidden())
            .child(typeset(text(move || name(1)), text::TITLE).text_color(color::foreground))
            .child(typeset(text(move || name(2)), text::BODY).text_color(color::muted_foreground).text_center()));
    let body = view()
        .w_full()
        .child(when(move || sort() == Some(0), move || image().src(props.src).alt(props.name).variant(ImageVariant::Contain)))
        .child(view().style_when(move || sort() != Some(1), |s| s.hidden()).bg(color::card).px(space::S3).child(scroll().max_h(space::S16 * 6.0).child(lines)))
        .child(when(move || sort() == Some(3), move || video(move || props.src.get().to_string()).muted(true).repeat(true).w_full().aspect_ratio(16.0 / 9.0).bg(color::card)))
        .child(view().style_when(move || matches!(sort(), Some(0) | Some(1) | Some(3)), |s| s.hidden()).child(stamp));
    view()
        .accessible(true)
        .label(props.label)
        .w_full()
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .style_when(move || plate(), |s| s.border(space::S0).bg(AdaptiveColor::TRANSPARENT).flex_col_reverse().gap(space::S2))
        .child(title)
        .child(body)
}
