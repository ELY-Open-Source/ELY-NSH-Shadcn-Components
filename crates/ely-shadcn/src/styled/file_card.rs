//! 0248 FileCard: one file as a card, its picture or its extension over its name, kind, size and date.

use nsh_core::prelude::*;

use crate::{
    Size,
    motion::state_transition,
    styled::{
        file_list::{button_gap, dotted, extension, file_name, glyph, ringed_inside, shaded},
        file_upload::{bytes, word},
        icon::{IconGlyph, IconVariant, icon},
        icon_button::{IconButtonVariant, icon_button},
        image::{ImageVariant, image},
        look,
        text::typeset,
    },
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`FileCard`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FileCardVariant {
    /// The picture over the words.
    #[default]
    Default,
    /// A small picture beside the words.
    Row,
}

/// The props of [`FileCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FileCardProps {
    /// The file's name.
    pub name: Prop<SharedString>,
    /// What kind of file it is, as written.
    #[prop(default)]
    pub kind: Prop<SharedString>,
    /// Its size in bytes; 0 shows none.
    #[prop(default)]
    pub bytes: Prop<f64>,
    /// When it last changed, as written.
    #[prop(default)]
    pub modified: Prop<SharedString>,
    /// A picture of it; empty shows an icon and the extension.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The texts, in order: open (`{name}`), download (`{name}`), delete (`{name}`), the size units split on `" | "`.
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
    /// The download button was pressed.
    Download,
    /// The delete button was pressed.
    Remove,
}

/// The picture's width over its height.
const RATIO: f32 = 16.0 / 10.0;

/// The narrowest a row keeps the date beside the kind and size in.
const BESIDE: f32 = space::S16.0 * 6.0;

/// The picture of a file, `row` a small square one: `src`, else the file's glyph over its extension.
fn cover(name: Prop<SharedString>, src: Prop<SharedString>, row: bool) -> View {
    let (ratio, size) = if row { (1.0, Size::Default) } else { (RATIO, Size::Large) };
    let blank = move || {
        let stamp = || typeset(text(move || SharedString::from(name.with(|n| extension(n)))), text::CAPTION).text_color(color::muted_foreground);
        view()
            .absolute()
            .inset(space::S0)
            .items_center()
            .justify_center()
            .gap(space::S1)
            .child(icon().glyph(Prop::bind(move || name.with(|n| glyph(n)))).variant(IconVariant::Muted).size(size))
            .child((!row).then(stamp))
    };
    view()
        .relative()
        .aspect_ratio(ratio)
        .overflow_hidden()
        .bg(color::muted)
        .child(when(move || src.with(|s| !s.is_empty()), move || image().src(src).ratio(ratio).variant(ImageVariant::Bleed)).otherwise(blank))
}

/// A card a press, Return or Space opens, with its download and delete buttons.
#[component]
pub fn FileCard(props: FileCardProps, cx: Scope<FileCardEvent>) -> impl IntoElement {
    let named = move |at: usize| SharedString::from(word(props.labels, at).replace("{name}", &props.name.get()));
    let size = move || if props.bytes.get() > 0.0 { bytes(props.bytes.get(), &word(props.labels, 3)) } else { String::new() };
    let row = move || props.variant.get() == FileCardVariant::Row;
    let quiet = |e: Text| typeset(e.number_of_lines(1), text::CAPTION).tabular_nums().text_color(color::muted_foreground);
    let slim = signal(!is_desktop());
    let dated = move || props.modified.with(|m| !m.is_empty());
    let details = move |date: bool| dotted([props.kind.get().to_string(), size(), if date { props.modified.get().to_string() } else { String::new() }]);
    let about = move || details(row() && !slim.get());
    let words = move || {
        view()
            .flex_1()
            .gap(space::S0_5)
            .child(file_name(props.name, text::LABEL))
            .child(when(move || !about().is_empty(), move || quiet(text(about))))
            .child(when(move || row() && slim.get() && dated(), move || quiet(text(props.modified))))
    };
    let action = move |glyph: IconGlyph, at: usize, event: FileCardEvent| {
        icon_button()
            .glyph(glyph)
            .label(Prop::bind(move || named(at)))
            .variant(IconButtonVariant::Ghost)
            .size(Size::Small)
            .on_press(move || cx.emit(event.clone()))
    };
    let actions = move || {
        view()
            .flex_row()
            .gap(button_gap())
            .child(action(IconGlyph::Download, 1, FileCardEvent::Download))
            .child(action(IconGlyph::Trash, 2, FileCardEvent::Remove))
    };
    let open = move || {
        nsh_base::button()
            .accessibility_label(move || Some(named(0)))
            .accessibility_description(move || details(true))
            .on_press(move || cx.emit(FileCardEvent::Open))
            .focus_visible(ringed_inside)
    };
    dynamic(move || {
        let card = state_transition(look::card(view()))
            .w_full()
            .overflow_hidden()
            .hover(shaded)
            .on_layout(move |b: &Bounds<Points>| slim.set(b.size.width.0 < BESIDE));
        if row() {
            card.flex_row()
                .items_center()
                .pr(space::S2)
                .child(
                    open()
                        .flex_1()
                        .flex_row()
                        .items_center()
                        .gap(space::S3)
                        .p(space::S2)
                        .rounded_l(radius::XL)
                        .child(cover(props.name, props.src, true).w(space::S12).flex_shrink_0().rounded(radius::MD))
                        .child(words()),
                )
                .child(actions())
        } else {
            let foot = view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .pl(space::S3)
                .pt(button_gap() / 2.0)
                .pr(space::S1_5)
                .pb(space::S1_5)
                .child(quiet(text(props.modified)).flex_1())
                .child(actions());
            card.child(
                open()
                    .rounded_t(radius::XL)
                    .child(cover(props.name, props.src, false).border_b(stroke::BORDER).border_color(color::border))
                    .child(view().p(space::S3).pb(space::S0).child(words())),
            )
            .child(foot)
        }
    })
}
