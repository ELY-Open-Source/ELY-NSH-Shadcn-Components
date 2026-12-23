//! 0248 FileCard: one file as a part plate; its extension stamped large on a dog-eared sheet or its picture, kind, size and date under it; hover folds the corner further and rules the card in vermilion (reference image 1 part plates, image 10 photo plates).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::{animate, state_transition},
    styled::{
        file_list::extension,
        file_upload::{bytes, units},
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        image::{ImageVariant, image},
        text::typeset,
    },
    tokens::{color, motion, space, stroke, text},
};

/// The look of a [`FileCard`]; `tile` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FileCardVariant {
    /// The sheet over the words.
    #[default]
    Tile,
    /// A small sheet beside the words.
    Row,
}

/// The props of [`FileCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FileCardProps {
    /// The file's name.
    pub name: Prop<SharedString>,
    /// What kind of file it is.
    #[prop(default)]
    pub kind: Prop<SharedString>,
    /// Its size in bytes.
    #[prop(default)]
    pub bytes: Prop<f64>,
    /// When it last changed, as written.
    #[prop(default)]
    pub modified: Prop<SharedString>,
    /// A picture of it; none stamps the extension.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Open (`{name}`), download (`{name}`), remove (`{name}`) and the size units, in that order.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FileCardVariant>,
}

/// What a [`FileCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FileCardEvent {
    /// The card was pressed.
    Open,
    /// The download key was pressed.
    Download,
    /// The remove key was pressed.
    Remove,
}

/// A card a press opens, its download and remove keys under the words.
#[component]
pub fn FileCard(props: FileCardProps, cx: Scope<FileCardEvent>) -> impl IntoElement {
    let name = move |i: usize| SharedString::from(props.labels.with(|l| l.get(i).map(|t| t.replace("{name}", &props.name.get())).unwrap_or_default()));
    let row = move || props.variant.get() == FileCardVariant::Row;
    let pictured = move || props.src.with(|s| !s.is_empty());
    let hovered = signal(false);
    let fold = animated_value(1.0);
    effect(move || animate(&fold, if hovered.get() { 1.6 } else { 1.0 }, motion::BASE, motion::OUT));
    let ear = view()
        .absolute()
        .top(space::S0)
        .right(space::S0)
        .size(space::S5)
        .origin_top_right()
        .bind_transform(TransformKind::Scale, &fold)
        .bg(color::background)
        .border_l(stroke::HAIRLINE)
        .border_b(stroke::HAIRLINE)
        .border_color(color::foreground);
    let sheet = view()
        .relative()
        .w_full()
        .aspect_ratio(4.0 / 3.0)
        .items_center()
        .justify_center()
        .bg(color::muted)
        .border(stroke::HAIRLINE)
        .border_color(color::foreground)
        .overflow_hidden()
        .style_when(move || row(), |s| s.w(space::S9).h(space::S9).aspect_ratio(1.0))
        .child(typeset(text(move || SharedString::from(extension(&props.name.get()))), text::READOUT).text_color(color::foreground).style_when(move || row(), |s| s.text_size(text::LABEL.size)))
        .child(when(pictured, move || view().absolute().inset(space::S0).child(image().src(props.src).alt(props.name).variant(ImageVariant::Bleed).ratio(4.0 / 3.0))))
        .child(ear);
    let words = view()
        .gap(space::S1)
        .flex_1()
        .child(typeset(text(props.name), text::LABEL).number_of_lines(1).text_color(color::foreground))
        .child(typeset(text(props.kind), text::MICRO).text_color(color::accent))
        .child(
            typeset(text(move || SharedString::from(format!("{}  {}", props.labels.with(|l| bytes(props.bytes.get(), &units(l, 3))), props.modified.get()))), text::MICRO)
                .text_color(color::muted_foreground),
        );
    let open = state_transition(nsh_base::button())
        .accessibility_label(move || Some(name(0)))
        .on_press(move || cx.emit(FileCardEvent::Open))
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .gap(space::S3)
        .flex_1()
        .style_when(move || row(), |s| s.flex_row().items_center())
        .child(sheet)
        .child(words);
    let keys = view()
        .flex_row()
        .gap(space::S1)
        .justify_end()
        .child(icon_button().glyph(IconGlyph::Download).label(Prop::bind(move || name(1))).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(FileCardEvent::Download)))
        .child(icon_button().glyph(IconGlyph::Trash).label(Prop::bind(move || name(2))).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(FileCardEvent::Remove)));
    view()
        .p(space::S3)
        .gap(space::S2)
        .bg(color::card)
        .border(stroke::HAIRLINE)
        .border_color(move || if hovered.get() { color::accent() } else { color::border() })
        .style_when(move || row(), |s| s.flex_row().items_center())
        .focus_within(|s| s.border_color(color::ring))
        .child(open)
        .child(keys)
}
