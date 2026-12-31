//! 0256 MarkdownEditor: Markdown source and its rendering in one frame, side by side or one at a time by tabs.

use nsh_base::{TextViewPart, TextViewParts};
use nsh_core::{
    element::{StyleRefinement, linked_signal},
    prelude::*,
};

use crate::{
    Size,
    motion::animate,
    styled::{
        code_editor::{editor_styles, source},
        look::{named, ringed, says},
        tab::{INSET, tab},
        text::typeset,
        text_field::caption,
    },
    tokens::{TypeStyle, color, motion, radius, space, stroke, text},
};

/// The modes of a [`MarkdownEditor`]; `split` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MarkdownEditorVariant {
    /// Source, both and rendering; it opens on both, on phones on the source.
    #[default]
    Split,
    /// Source and rendering, one at a time.
    Tabs,
}

/// The props of [`MarkdownEditor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MarkdownEditorProps {
    /// The heading above the editor; screen readers name the source by it.
    pub label: Prop<SharedString>,
    /// The Markdown; the editor keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The words, in order: the source, rendering and side by side modes, and the word count with `{n}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The modes it offers.
    #[prop(default)]
    pub variant: Prop<MarkdownEditorVariant>,
    /// The height: 16, 10 or 24 lines.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`MarkdownEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MarkdownEditorEvent {
    /// The Markdown changed: the whole new text.
    Change(String),
}

/// What the frame shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Source,
    Split,
    Page,
}

impl Mode {
    /// The place of its name in `labels`.
    fn name(self) -> usize {
        match self {
            Mode::Source => 0,
            Mode::Page => 1,
            Mode::Split => 2,
        }
    }
}

/// The least width the two panes stand side by side in; below it one is over the other.
const WIDE: f32 = space::S16.0 * 7.0;

/// The lines at `size`.
fn rows(size: Size) -> f32 {
    match size {
        Size::Small => 10.0,
        Size::Default => 16.0,
        Size::Large => 24.0,
    }
}

/// The rendering's headings, on this library's type scale.
fn parts() -> TextViewParts {
    let heading = |style: TypeStyle| move |s: StyleRefinement| s.text_size(style.size).line_height(style.line_height);
    TextViewParts::new().part(TextViewPart::Heading1, heading(text::H2)).part(TextViewPart::Heading2, heading(text::TITLE)).part(TextViewPart::Heading3, heading(text::LABEL))
}

/// The rendering follows every keystroke; the arrow keys move between the tabs.
#[component]
pub fn MarkdownEditor(props: MarkdownEditorProps, cx: Scope<MarkdownEditorEvent>) -> impl IntoElement {
    let tabbed = move || props.variant.get() == MarkdownEditorVariant::Tabs;
    let word = move |at: usize| props.labels.with(|l| l.get(at).filter(|w| says(w)).cloned().unwrap_or_default());
    let typed = linked_signal(move || props.value.get());
    let modes = move || if tabbed() { vec![Mode::Source, Mode::Page] } else { vec![Mode::Source, Mode::Split, Mode::Page] };
    // Without a named tab that shows the source, the page alone would have no way back to it; the source stays, beside the page or by itself.
    let returns = computed(move || modes().into_iter().any(|mode| mode != Mode::Page && !word(mode.name()).is_empty()));
    let chosen = linked_signal(move || {
        returns.get();
        if tabbed() || !is_desktop() { Mode::Source } else { Mode::Split }
    });
    let words = computed(move || typed.with(|s| s.split_whitespace().filter(|w| w.contains(char::is_alphanumeric)).count()));
    let (focused, wide) = (signal(false), signal(true));
    let stacked = move || chosen.get() == Mode::Split && !wide.get();
    let height = move || text::CODE.line_height * rows(props.size.get()) + space::S3 * 2.0;
    let pane = move || if stacked() { height() / 2.0 } else { height() };
    provide_context(parts());
    let editor = move || {
        source(focused)
            .value(move || Some(typed.get()))
            .language(Some(SharedString::from("markdown")))
            .accessibility_label(move || Some(props.label.get()))
            .line_numbers(false)
            .folding(false)
            .soft_wrap(true)
            .styles(editor_styles(|s| s.px(space::S4).py(space::S3)))
            .on_change(move |change: &nsh_base::EditorChange| {
                typed.set(change.value.clone());
                cx.emit(MarkdownEditorEvent::Change(change.value.to_string()));
            })
            .style_when(move || !stacked(), |s| s.flex_1())
            .min_w(space::S0)
            .h(pane)
    };
    let page = move || {
        let shown = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
        animate(&shown, 1.0, motion::BASE, motion::OUT);
        scroll().style_when(move || !stacked(), |s| s.flex_1()).min_w(space::S0).h(pane).bind_opacity(&shown).child(
            typeset(nsh_base::text_view(), text::BODY).markdown(move || Some(typed.get())).selectable(true).px(space::S4).py(space::S3).gap(space::S2).text_color(color::card_foreground),
        )
    };
    let tabs = move || nsh_base::tabs().accessibility_label(move || Some(props.label.get())).child(dynamic(move || {
        view().flex_row().p(INSET).rounded(radius::LG).bg(color::muted).children(
            modes().into_iter().filter(|mode| !word(mode.name()).is_empty()).map(move |mode| tab().label(move || word(mode.name())).selected(move || chosen.get() == mode).size(Size::Small).on_press(move || chosen.set(mode))),
        )
    }));
    let count = move || SharedString::from(word(3).replace("{n}", &words.get().to_string()));
    let header = move || view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(space::S2)
        .p(space::S2)
        .pr(space::S4)
        .border_b(stroke::BORDER)
        .border_color(color::border)
        .child(when(move || returns.get(), tabs))
        .child(named(count, move || typeset(text(count).number_of_lines(1), text::CAPTION).flex_shrink(1.0).tabular_nums().text_color(color::muted_foreground)));
    let rule = move || view().bg(color::border).w(move || if stacked() { Length::Auto } else { stroke::BORDER.into() }).h(move || if stacked() { stroke::BORDER.into() } else { Length::Auto });
    view().w_full().gap(space::S2).child(caption(text(props.label).number_of_lines(1))).child(
        view()
            .rounded(radius::LG)
            .border(stroke::BORDER)
            .border_color(color::input)
            .bg(color::card)
            .overflow_hidden()
            .style_when(move || focused.get(), ringed)
            .on_layout(move |frame: &Bounds<Points>| wide.set(frame.size.width.0 >= WIDE))
            .child(when(move || returns.get() || !word(3).is_empty(), header))
            .child(
                view()
                    .style_when(move || !stacked(), |s| s.flex_row())
                    .child(when(move || chosen.get() != Mode::Page, editor))
                    .child(when(move || chosen.get() == Mode::Split, rule))
                    .child(when(move || chosen.get() != Mode::Source, page)),
            ),
    )
}
