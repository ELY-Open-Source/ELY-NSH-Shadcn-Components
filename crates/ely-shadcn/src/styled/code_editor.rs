//! 0257 CodeEditor: code to edit under its file name, with numbered lines, highlighting, the caret's place and a copy button.

use std::time::Duration;

use nsh_base::{EditorDecoration, EditorElement, EditorGutterMark, EditorStyles, text_view::PartStyle};
use nsh_core::{
    TransformKind,
    element::{StyleRefinement, linked_signal},
    prelude::*,
};

use crate::{
    Size,
    motion::{animate, spring},
    styled::{
        copy_button::{CopyButtonVariant, copy_button},
        icon::{IconGlyph, IconVariant, icon},
        look::{named, ringed, says},
        rich_text_editor::part,
        text::{fill, typeset},
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`CodeEditor`]; `panel` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CodeEditorVariant {
    /// A bordered card, the file name and the copy button over the code.
    #[default]
    Panel,
    /// The code alone on a quiet fill, the copy button at its top right.
    Bare,
}

/// The props of [`CodeEditor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeEditorProps {
    /// What screen readers call the editor.
    pub label: Prop<SharedString>,
    /// The code; the editor keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The file name over the code, not shown in the bare look; its extension picks the highlighting.
    #[prop(default)]
    pub filename: Prop<SharedString>,
    /// The words, in order: the caret's place with `{line}` and `{col}`, the language, the copy button, and what shows for a moment after a copy.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CodeEditorVariant>,
    /// The height: 16, 8 or 24 lines.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`CodeEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CodeEditorEvent {
    /// The code changed: the whole new text.
    Change(String),
    /// The code went on the clipboard.
    Copy,
}

/// The lines at `size`.
fn rows(size: Size) -> f32 {
    match size {
        Size::Small => 8.0,
        Size::Default => 16.0,
        Size::Large => 24.0,
    }
}

/// NSH's editor in this library's code face; its current line is shaded while `focused`, which it keeps.
pub(crate) fn source(focused: Signal<bool>) -> EditorElement {
    nsh_base::editor()
        .font_family(Some(SharedString::from(text::CODE.font)))
        .font_size(text::CODE.size)
        .line_height(text::CODE.line_height)
        .active_line(focused)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
}

/// The parts of [`source`]: the current line in the accent fill, `room` around the text.
pub(crate) fn editor_styles(room: impl FnOnce(StyleRefinement) -> StyleRefinement) -> EditorStyles {
    let mut styles = EditorStyles::default();
    styles.active_line = Some(PartStyle(part(|s| s.bg(color::accent))));
    styles.content = Some(PartStyle(part(room)));
    styles
}

/// How much of a gutter a finger wide stands before its numbers.
pub(crate) const LEAD: Points = Points(size::TOUCH_MIN.0 - space::S4.0);

/// The parts of a [`source`] with numbered lines; on touch screens, where a press takes a number, each fills a finger's width.
pub(crate) fn numbered_styles() -> EditorStyles {
    let mut styles = editor_styles(|s| s.pl(space::S3).pr(space::S4));
    let touch = !is_desktop();
    styles.gutter = Some(PartStyle(part(|s| if touch { s.px(space::S0) } else { s })));
    styles.line_number = touch.then(|| PartStyle(part(|s| s.w(size::TOUCH_MIN).ml(-LEAD).line_height(size::TOUCH_MIN))));
    styles
}

/// A clear mark whose strip widens a numbered gutter to a finger's width on touch screens.
pub(crate) fn lead() -> Vec<EditorDecoration> {
    if is_desktop() {
        return vec![];
    }
    let mut mark = EditorDecoration::default();
    mark.gutter = Some({
        let mut clear = EditorGutterMark::default();
        clear.style = Some(part(|s| s.bg(AdaptiveColor::TRANSPARENT)));
        clear
    });
    vec![mark]
}

/// A dot springs in beside the file name while the code differs from what the app gave.
#[component]
pub fn CodeEditor(props: CodeEditorProps, cx: Scope<CodeEditorEvent>) -> impl IntoElement {
    let panel = move || props.variant.get() == CodeEditorVariant::Panel;
    let word = move |at: usize| props.labels.with(|l| l.get(at).filter(|w| says(w)).cloned().unwrap_or_default());
    let typed = linked_signal(move || props.value.get());
    let edited = computed(move || typed.with(|now| props.value.with(|given| now != given)));
    let (caret, focused) = (signal((1_u32, 1_u32)), signal(false));
    let dot = animated_value(0.0);
    effect(move || spring(&dot, if edited.get() { 1.0 } else { 0.0 }, motion::SNAP));
    let (copied, copies) = (signal(false), stored(0_u32));
    // The word is for the code copied: other code has not been.
    effect(move || {
        typed.with(|_| ());
        copied.set(false);
    });
    let copy = move || {
        cx.emit(CodeEditorEvent::Copy);
        copied.set(true);
        let this = copies.with(|n| {
            *n += 1;
            *n
        });
        set_timeout(Duration::from_millis(motion::HOLD as u64), move || {
            if copies.with(|n| *n) == this {
                copied.set(false);
            }
        });
    };
    let copier = move || {
        let said = move || {
            let shown = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
            animate(&shown, 1.0, motion::FAST, motion::OUT);
            typeset(text(move || word(3)).number_of_lines(1), text::CAPTION).text_color(color::muted_foreground).bind_opacity(&shown)
        };
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .child(when(move || copied.get() && !word(3).is_empty(), said))
            .child(named(move || word(2), move || copy_button().value(move || typed.get()).label(move || word(2)).variant(CopyButtonVariant::Ghost).size(Size::Small).on_copy(copy)))
    };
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
            .child(icon().glyph(IconGlyph::File).variant(IconVariant::Muted).size(Size::Small))
            .child(named(move || props.filename.get(), move || typeset(text(props.filename).number_of_lines(1), text::CODE).flex_shrink(1.0)))
            .child(view().size(space::S1_5).flex_shrink_0().rounded(radius::FULL).bg(color::primary).bind_transform(TransformKind::Scale, &dot))
            .child(view().flex_1())
            .child(copier())
    };
    let editor = source(focused)
        .value(move || Some(typed.get()))
        .language(move || Some(props.filename.get()))
        .accessibility_label(move || Some(props.label.get()))
        .folding(is_desktop())
        .gutter_decorations_width(LEAD)
        .decorations(lead())
        .styles(numbered_styles())
        .on_change(move |change: &nsh_base::EditorChange| {
            typed.set(change.value.clone());
            cx.emit(CodeEditorEvent::Change(change.value.to_string()));
        })
        .on_selection_change(move |all: &Vec<nsh_base::EditorSelection>| {
            if let Some(last) = all.last() {
                caret.set((last.head.line + 1, last.head.column + 1));
            }
        })
        .h(move || text::CODE.line_height * rows(props.size.get()));
    let place = move || fill(&word(0), &[("line", &caret.get().0.to_string()), ("col", &caret.get().1.to_string())]);
    let quiet = |words: Text| typeset(words.number_of_lines(1), text::CAPTION).text_color(color::muted_foreground);
    let status = move || view()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(space::S4)
        .h(space::S8)
        .px(space::S4)
        .border_t(stroke::BORDER)
        .border_color(color::border)
        .child(named(place, move || quiet(text(place)).flex_shrink(1.0).tabular_nums()))
        .child(named(move || word(1), move || quiet(text(move || word(1))).flex_shrink(1.0)));
    view()
        .w_full()
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(move || if panel() { color::border() } else { AdaptiveColor::TRANSPARENT })
        .bg(move || if panel() { color::card() } else { color::muted() })
        .text_color(color::card_foreground)
        .overflow_hidden()
        .style_when(move || focused.get(), ringed)
        .child(when(panel, header))
        .child(when(move || !panel() && !word(2).is_empty(), move || view().items_end().pt(space::S2).pr(space::S2).child(copier())))
        .child(view().py(space::S3).child(editor))
        .child(when(move || !word(0).is_empty() || !word(1).is_empty(), status))
}
