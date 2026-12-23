//! 0256 MarkdownEditor: Markdown source beside its rendering; a mode switch shows the source, the page or both (reference image 9 db.query console, image 2 panel headers).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    SegmentedControlVariant, Size,
    motion::animate,
    styled::{segmented_control::segmented_control, text::typeset},
    tokens::{color, motion, radius, space, stroke, text},
};

/// The modes of a [`MarkdownEditor`]; `split` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MarkdownEditorVariant {
    /// Edit, split and preview; split starts on desktops, edit on phones.
    #[default]
    Split,
    /// Edit and preview, one at a time.
    Tabs,
}

/// The props of [`MarkdownEditor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MarkdownEditorProps {
    /// The heading over the mode switch; screen readers name the editor by it.
    pub label: Prop<SharedString>,
    /// The Markdown; the editor keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The words: the edit, preview and split modes, the word count (`{n}`).
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The modes.
    #[prop(default)]
    pub variant: Prop<MarkdownEditorVariant>,
    /// The pane height: 16, 10 or 24 rows.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`MarkdownEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MarkdownEditorEvent {
    /// The Markdown changed: the whole new text.
    Change(String),
}

/// What the panes show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Edit,
    Split,
    Preview,
}

/// The pane rows at `size`.
fn rows(size: Size) -> u32 {
    match size {
        Size::Small => 10,
        Size::Default => 16,
        Size::Large => 24,
    }
}

/// A Markdown editor: the page slides in from the right as it opens, and in split mode the seam between the panes flashes vermilion each time the page renders an edit.
#[component]
pub fn MarkdownEditor(props: MarkdownEditorProps, cx: Scope<MarkdownEditorEvent>) -> impl IntoElement {
    let tabbed = move || props.variant.get() == MarkdownEditorVariant::Tabs;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let source = signal(props.value.get_untracked().to_string());
    effect(move || source.set(props.value.get().to_string()));
    let chosen = signal(None::<Mode>);
    let mode = move || chosen.get().unwrap_or(if tabbed() || !is_desktop() { Mode::Edit } else { Mode::Split });
    let modes = move || if tabbed() { vec![Mode::Edit, Mode::Preview] } else { vec![Mode::Edit, Mode::Split, Mode::Preview] };
    let words = computed(move || source.with(|s| s.split_whitespace().filter(|w| w.chars().any(char::is_alphanumeric)).count()));
    let tall = move || px((text::BODY.line_height.0 + space::S1.0) * rows(props.size.get()) as f32);
    let seam = animated_value(0.0);
    effect(move || {
        source.with(|_| ());
        if mode() == Mode::Split && !reduce_motion() {
            seam.keyframes([Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::SLOW).easing(motion::OUT));
        }
    });
    let editor = move || {
        nsh_base::editor()
            .value(move || Some(SharedString::from(source.get())))
            .language(Some(SharedString::from("markdown")))
            .accessibility_label(move || Some(props.label.get()))
            .font_family(Some(SharedString::from(text::INPUT.font)))
            .font_size(text::BODY.size)
            .line_height(text::BODY.line_height + space::S1)
            .soft_wrap(true)
            .on_change(move |value: &SharedString| {
                source.set(value.to_string());
                cx.emit(MarkdownEditorEvent::Change(value.to_string()));
            })
            .flex_1()
            .basis(space::S0)
            .min_w(space::S0)
            .h(tall)
            .bg(color::card)
    };
    let page = move || {
        let enter = animated_value(if reduce_motion() { 0.0 } else { space::S5.0 });
        animate(&enter, 0.0, motion::BASE, motion::OUT);
        scroll()
            .flex_1()
            .basis(space::S0)
            .min_w(space::S0)
            .h(tall)
            .bg(color::background)
            .bind_transform(TransformKind::TranslateX, &enter)
            .child(nsh_base::text_view().markdown(move || Some(SharedString::from(source.get()))).p(space::S4))
    };
    let names = move || modes().iter().map(|m| word(match m {
        Mode::Edit => 0,
        Mode::Preview => 1,
        Mode::Split => 2,
    })).collect::<Vec<_>>();
    view()
        .w_full()
        .gap(space::S2)
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_end()
                .justify_between()
                .gap(space::S2)
                .child(
                    segmented_control()
                        .label(props.label)
                        .items(Prop::bind(names))
                        .value(Prop::bind(move || modes().iter().position(|m| *m == mode()).unwrap_or(0) as u32))
                        .variant(SegmentedControlVariant::Solid)
                        .size(Size::Small)
                        .on_change(move |i: &u32| chosen.set(modes().get(*i as usize).copied())),
                )
                .child(typeset(text(move || word(3).replace("{n}", &words.get().to_string())), text::LABEL).text_color(color::muted_foreground)),
        )
        .child(
            view()
                .relative()
                .flex_row()
                .rounded(radius::MICRO)
                .border(stroke::BORDER)
                .border_color(color::foreground)
                .overflow_hidden()
                .child(when(move || mode() != Mode::Preview, editor))
                .child(when(
                    move || mode() == Mode::Split,
                    move || view().w(stroke::BORDER).bg(color::foreground).child(view().size_full().bg(color::accent).opacity(0.0).bind_opacity(&seam)),
                ))
                .child(when(move || mode() != Mode::Edit, page)),
        )
}
