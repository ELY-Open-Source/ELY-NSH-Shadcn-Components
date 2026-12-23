//! 0257 CodeEditor: source in a framed editor with numbered lines, highlighting by file type, a caret readout and a copy key (reference image 6 terminal panels, image 2 panel headers).

use std::time::Duration;

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        copy_button::{CopyButtonVariant, copy_button},
        text::typeset,
    },
    tokens::{color, icon, motion, radius, size, space, stroke, text},
};

/// The look of a [`CodeEditor`]; `panel` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CodeEditorVariant {
    /// An ink header with the file tab over the editor, a status line under it.
    #[default]
    Panel,
    /// The editor alone in a muted frame, the readout in its corner.
    Bare,
}

/// The props of [`CodeEditor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeEditorProps {
    /// What screen readers call the editor.
    pub label: Prop<SharedString>,
    /// The source; the editor keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The file name on the tab; its extension picks the highlighting.
    #[prop(default)]
    pub filename: Prop<SharedString>,
    /// The words: the caret readout (`{line}`, `{col}`), the language tag, the copy key, the copied stamp.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CodeEditorVariant>,
    /// The editor height: 16, 8 or 24 rows.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`CodeEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CodeEditorEvent {
    /// The source changed: the whole new text.
    Change(String),
    /// The source went on the clipboard.
    Copy,
}

/// The editor rows at `size`.
fn rows(size: Size) -> u32 {
    match size {
        Size::Small => 8,
        Size::Default => 16,
        Size::Large => 24,
    }
}

/// A code editor: a vermilion dot pops beside the file name once the source differs from what the app gave, the caret readout follows the caret, and a COPIED stamp slides in after a copy.
#[component]
pub fn CodeEditor(props: CodeEditorProps, cx: Scope<CodeEditorEvent>) -> impl IntoElement {
    let panel = move || props.variant.get() == CodeEditorVariant::Panel;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let source = signal(props.value.get_untracked().to_string());
    effect(move || source.set(props.value.get().to_string()));
    let edited = computed(move || source.with(|s| props.value.with(|v| s.as_str() != v.as_ref())));
    let caret = signal((1u32, 1u32));
    let dot = animated_value(0.0);
    effect(move || animate(&dot, if edited.get() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
    let (stamp, copies) = (animated_value(0.0), signal(0u32));
    let copied = move || {
        cx.emit(CodeEditorEvent::Copy);
        copies.update(|n| *n += 1);
        let this = copies.get_untracked();
        animate(&stamp, 1.0, motion::FAST, motion::OUT);
        set_timeout(Duration::from_millis(motion::HOLD as u64), move || {
            if copies.get_untracked() == this {
                animate(&stamp, 0.0, motion::BASE, motion::IN);
            }
        });
    };
    let mut classes = nsh_base::EditorClasses::default();
    classes.active_line_number = Some(SharedString::from("text-accent"));
    classes.gutter = Some(SharedString::from("border-r border-border"));
    let editor = nsh_base::editor()
        .value(move || Some(SharedString::from(source.get())))
        .language(move || Some(props.filename.get()))
        .accessibility_label(move || Some(props.label.get()))
        .font_family(Some(SharedString::from(text::INPUT.font)))
        .font_size(text::BODY.size)
        .line_height(text::BODY.line_height + space::S1)
        .min_rows(move || Some(rows(props.size.get())))
        .max_rows(move || Some(rows(props.size.get())))
        .classes(classes)
        .on_change(move |value: &SharedString| {
            source.set(value.to_string());
            cx.emit(CodeEditorEvent::Change(value.to_string()));
        })
        .on_selection_change(move |all: &Vec<nsh_base::EditorSelection>| {
            if let Some(last) = all.last() {
                caret.set((last.head.line + 1, last.head.column + 1));
            }
        })
        .w_full()
        .bg(color::card);
    let position = move || typeset(text(move || word(0).replace("{line}", &caret.get().0.to_string()).replace("{col}", &caret.get().1.to_string())), text::BODY).text_color(color::muted_foreground);
    let stamped = move || {
        typeset(text(move || word(3)), text::LABEL)
            .px(space::S2)
            .border(stroke::HAIRLINE)
            .border_color(color::accent)
            .text_color(color::accent)
            .opacity(0.0)
            .bind_opacity(&stamp)
            .bind_transform(TransformKind::TranslateX, &stamp.interpolate(&[0.0, 1.0], &[space::S4.0, 0.0]))
    };
    let copier = move |quiet: bool| copy_button().value(move || SharedString::from(source.get())).label(move || word(2)).variant(if quiet { CopyButtonVariant::Quiet } else { CopyButtonVariant::Outline }).size(Size::Small).on_copy(copied);
    view()
        .w_full()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(move || if panel() { color::foreground() } else { color::border() })
        .overflow_hidden()
        .child(when(panel, move || {
            view()
                .flex_row()
                .items_end()
                .justify_between()
                .h(size::PANEL_HEADER)
                .pl(space::S2)
                .pr(space::S3)
                .bg(color::inverse)
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(space::S2)
                        .h(space::S6)
                        .px(space::S3)
                        .rounded(radius::KEY)
                        .bg(color::card)
                        .child(typeset(text(props.filename), text::LABEL).text_color(color::foreground))
                        .child(view().size(icon::INDICATOR * 2.0).rounded(radius::PILL).bg(color::accent).bind_transform(TransformKind::Scale, &dot)),
                )
                .child(view().flex_row().items_center().gap(space::S2).h_full().child(stamped()).child(copier(false)))
        }))
        .child(view().relative().child(editor).child(when(move || !panel(), move || view().absolute().top(space::S1).right(space::S1).flex_row().items_center().gap(space::S2).child(stamped()).child(copier(true)))))
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .h(space::S6)
                .px(space::S3)
                .border_t(stroke::HAIRLINE)
                .border_color(color::border)
                .bg(move || if panel() { color::muted() } else { color::card() })
                .child(position())
                .child(typeset(text(move || word(1)), text::MICRO).px(space::S1).border(stroke::HAIRLINE).border_color(color::border).text_color(color::muted_foreground)),
        )
}
