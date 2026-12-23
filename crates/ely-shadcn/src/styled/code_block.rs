//! 0064 CodeBlock: highlighted code with numbered lines under its file name, chosen lines shaded, and a button that copies it.

use nsh_base::{
    TextViewPart, TextViewParts, text_view,
    text_view::{Block, Document},
};
use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{
        copy_button::{CopyButtonVariant, copy_button},
        icon::{IconGlyph, IconVariant, icon},
        look::named,
        text::typeset,
    },
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`CodeBlock`]; `panel` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CodeBlockVariant {
    /// A bordered card, the file name and the copy button over the code.
    #[default]
    Panel,
    /// The code alone on a quiet fill, the copy button at its top right.
    Bare,
}

/// The props of [`CodeBlock`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockProps {
    /// The code; lines split at line breaks.
    pub code: Prop<SharedString>,
    /// The file name over the code, not shown in the bare look; empty shows none; its extension picks the highlighting.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// What screen readers call the copy button.
    #[prop(default)]
    pub copy: Prop<SharedString>,
    /// The numbers of the lines to shade, from 1; those the code does not have are left out.
    #[prop(default)]
    pub marked: Prop<Vec<u32>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CodeBlockVariant>,
}

/// What a [`CodeBlock`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CodeBlockEvent {
    /// The code went on the clipboard.
    Copy,
}

/// The shade behind line `n` across the whole block, and its rail.
fn band(n: u32, shade: impl Fn() -> AdaptiveColor + 'static) -> View {
    view()
        .absolute()
        .left(space::S0)
        .right(space::S0)
        .top(space::S4 + text::CODE.line_height * (n - 1) as f32)
        .h(text::CODE.line_height)
        .bg(shade)
        .child(view().w(stroke::LINE).h_full().bg(color::primary))
}

/// A block that narrows to the space left in a row: the numbers stay in place while long lines scroll sideways.
#[component]
pub fn CodeBlock(props: CodeBlockProps, cx: Scope<CodeBlockEvent>) -> impl IntoElement {
    let panel = move || props.variant.get() == CodeBlockVariant::Panel;
    let copier = move || copy_button().value(props.code).label(props.copy).variant(CopyButtonVariant::Ghost).size(Size::Small).on_copy(move || cx.emit(CodeBlockEvent::Copy));
    let document = move || {
        let language = props.title.with(|t| t.rsplit_once('.').map(|(_, extension)| extension.to_string()));
        Some(Document::new(vec![Block::CodeBlock(nsh_base::text_view::CodeBlock::new(language, props.code.get().to_string()))]))
    };
    let shade = move || if panel() { color::muted() } else { color::card() };
    provide_context(
        TextViewParts::new()
            .part(TextViewPart::CodeBlock, |s| s.border(space::S0).rounded(radius::NONE).bg(|| AdaptiveColor::TRANSPARENT).text_size(text::CODE.size).line_height(text::CODE.line_height))
            .part(TextViewPart::CodeBlockCode, |s| s.p(space::S0).pr(space::S4)),
    );
    // In the bare look long lines end before the copy button.
    let beside = move || if panel() || props.copy.with(|c| c.is_empty()) { space::S0 } else { space::S12 };
    let count = computed(move || props.code.with(|c| c.split('\n').count()) as u32);
    let numbers = move || SharedString::from((1..=count.get()).map(|n| n.to_string()).collect::<Vec<_>>().join("\n"));
    let name = move || {
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .child(icon().glyph(IconGlyph::File).variant(IconVariant::Muted).size(Size::Small))
            .child(typeset(text(props.title).number_of_lines(1), text::CODE).flex_1())
    };
    let headed = computed(move || panel() && !(props.title.with(|t| t.is_empty()) && props.copy.with(|c| c.is_empty())));
    let header = move || {
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .h(size::HEADER)
            .pl(space::S4)
            .pr(space::S2)
            .border_b(stroke::BORDER)
            .border_color(color::border)
            .child(view().flex_1().min_w(space::S0).child(named(move || props.title.get(), name)))
            .child(named(move || props.copy.get(), copier))
    };
    view()
        .flex_shrink(1.0)
        .min_w(space::S0)
        .min_h(auto())
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(move || if panel() { color::border() } else { AdaptiveColor::TRANSPARENT })
        .bg(move || if panel() { color::card() } else { color::muted() })
        .text_color(color::card_foreground)
        .overflow_hidden()
        .child(dynamic(move || headed.get().then(header)))
        .child(
            view()
                .relative()
                .py(space::S4)
                .child(dynamic(move || props.marked.get().into_iter().filter(|n| (1..=count.get()).contains(n)).map(|n| band(n, shade)).collect::<Vec<_>>()))
                .child(
                    view()
                        .flex_row()
                        .child(typeset(text(numbers), text::CODE).flex_shrink(0.0).px(space::S4).text_right().accessibility_elements_hidden(true).text_color(color::muted_foreground))
                        .child(text_view().document(document).selectable(true).flex_1().min_w(space::S0).mr(beside).text_color(color::card_foreground)),
                )
                .child(dynamic(move || (!panel()).then(|| view().absolute().top(space::S2).right(space::S2).rounded(radius::MD).bg(color::muted).child(named(move || props.copy.get(), copier))))),
        )
}
