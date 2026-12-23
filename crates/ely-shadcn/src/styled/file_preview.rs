//! 0251 FilePreview: one file shown by its kind, a picture, numbered lines of text or a clip; other files say that they have no preview.

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{
        badge::{BadgeVariant, badge},
        button::{ButtonVariant, button},
        file_list::{FileKind, extension, file_name, glyph, kind},
        file_upload::{piece, word},
        icon::{IconElement, IconGlyph, IconVariant, icon},
        icon_button::{IconButtonVariant, icon_button},
        image::{ImageVariant, image},
        look,
        look::{named, says},
        text::typeset,
    },
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`FilePreview`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FilePreviewVariant {
    /// A card: the file's name, its kind and the download button over the preview.
    #[default]
    Default,
    /// The preview without a card, the name under it.
    Plain,
}

/// The props of [`FilePreview`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FilePreviewProps {
    /// What screen readers call the preview.
    pub label: Prop<SharedString>,
    /// The file's name; its extension picks how it is shown.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Where a picture or a clip loads from.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The contents of a text file.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The texts, in order: the kinds image, text, audio, video and PDF split on `" | "`, the title and the line for files without a preview, the download button.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FilePreviewVariant>,
}

/// What a [`FilePreview`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FilePreviewEvent {
    /// The download button was pressed.
    Download,
}

/// The highest a text file gets before it scrolls.
const TALLEST: Points = px(space::S16.0 * 6.0);

/// The narrowest a title bar spells its download button in.
const SPELLED: f32 = space::S16.0 * 5.0;

/// The shape of a clip, and of what stands in for a file without a preview.
const RATIO: f32 = 16.0 / 9.0;

/// A glyph over a title and a line, in the middle of its container.
pub(crate) fn notice(mark: IconElement, title: impl Fn() -> SharedString + Copy + 'static, line: impl Fn() -> SharedString + Copy + 'static) -> View {
    view()
        .items_center()
        .justify_center()
        .gap(space::S1)
        .p(space::S4)
        .child(view().pb(space::S2).child(mark.size(Size::Large)))
        .child(when(move || !title().is_empty(), move || typeset(text(title), text::LABEL).text_center()))
        .child(when(move || !line().is_empty(), move || typeset(text(line), text::BODY).text_center().text_color(color::muted_foreground)))
}

/// A preview as wide as its container; long lines of text scroll sideways beside their numbers.
#[component]
pub fn FilePreview(props: FilePreviewProps, cx: Scope<FilePreviewEvent>) -> impl IntoElement {
    let word = move |at: usize| word(props.labels, at);
    let plain = move || props.variant.get() == FilePreviewVariant::Plain;
    let holds = computed(move || props.name.with(|n| kind(n)));
    let shows = computed(move || match holds.get() {
        Some(FileKind::Text) => Some(FileKind::Text),
        Some(at @ (FileKind::Image | FileKind::Video)) if props.src.with(|s| says(s)) => Some(at),
        _ => None,
    });
    let kind_name = move || match holds.get() {
        Some(kind) => piece(&word(0), kind as usize),
        None => SharedString::from(props.name.with(|n| extension(n))),
    };
    let mark = move || icon().glyph(Prop::bind(move || props.name.with(|n| glyph(n)))).variant(IconVariant::Muted);
    let width = signal(f32::MAX);
    let spelled = computed(move || width.get() >= SPELLED);
    let (label, report) = (Prop::bind(move || word(3)), move || cx.emit(FilePreviewEvent::Download));
    let spelled_out = move || button().label(label).icon(IconGlyph::Download).variant(ButtonVariant::Outline).size(Size::Small).on_press(report);
    let glyph_alone = move || icon_button().label(label).glyph(IconGlyph::Download).variant(IconButtonVariant::Ghost).size(Size::Small).on_press(report);
    let title = view()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .min_h(size::HEADER)
        .style_when(move || !plain(), |s| s.pl(space::S4).pr(space::S2).border_b(stroke::BORDER).border_color(color::border))
        .child(mark().size(Size::Small))
        .child(file_name(props.name, text::LABEL).flex_1())
        .child(when(move || !kind_name().is_empty(), move || view().max_w(relative(0.3)).child(badge().label(Prop::bind(kind_name)).variant(BadgeVariant::Secondary).self_center())))
        .child(view().max_w(relative(0.4)).child(named(move || word(3), move || when(spelled, spelled_out).otherwise(glyph_alone))));
    let lines = move || {
        let count = move || props.text.with(|t| t.lines().count().max(1));
        let numbers = move || SharedString::from((1..=count()).map(|n| n.to_string()).collect::<Vec<_>>().join("\n"));
        let gutter = typeset(text(numbers), text::CODE).flex_shrink_0().px(space::S4).text_right().text_color(color::muted_foreground);
        let code = typeset(text(props.text), text::CODE).pr(space::S4).whitespace_nowrap().select_text();
        scroll().max_h(TALLEST).child(
            view()
                .flex_row()
                .py(space::S4)
                .child(gutter.accessibility_elements_hidden(true))
                .child(scroll().horizontal().scrollbar(false).flex_1().child(code)),
        )
    };
    let picture = move || {
        let whole = image().src(props.src).alt(props.name).fallback(Prop::bind(move || word(1))).ratio(RATIO).variant(ImageVariant::Contain);
        view().p(move || if plain() { space::S0 } else { space::S4 }).bg(color::muted).child(whole)
    };
    let clip = move || video(move || props.src.get().to_string()).muted(true).repeat(true).controls(true).w_full().aspect_ratio(RATIO).bg(color::muted);
    let body = dynamic(move || match shows.get() {
        Some(FileKind::Image) => picture().into_element(),
        Some(FileKind::Video) => clip().into_element(),
        Some(_) => lines().into_element(),
        None => notice(mark(), move || word(1), move || word(2)).aspect_ratio(RATIO).bg(color::muted).into_element(),
    });
    let preview = view()
        .overflow_hidden()
        .style_when(plain, |s| s.rounded(radius::LG).border(stroke::BORDER).border_color(color::border))
        .child(body);
    look::card(view())
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .overflow_hidden()
        .style_when(plain, |s| s.flex_col_reverse().rounded(|| radius::NONE).border(|| space::S0).bg(|| AdaptiveColor::TRANSPARENT).shadow_none())
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .child(title)
        .child(preview)
}
