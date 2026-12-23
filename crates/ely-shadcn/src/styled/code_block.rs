//! 0064 CodeBlock: code in a framed panel with an ink header, numbered lines that scan in one after another, marked lines on a vermilion rail and a copy key (reference image 6 terminal panels, image 2 panel headers).

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{
        copy_button::{CopyButtonVariant, copy_button},
        text::{measure, typeset},
    },
    tokens::{color, icon, motion, radius, size, space, stroke, text},
};

/// The look of a [`CodeBlock`]; `panel` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CodeBlockVariant {
    /// Ink header with the title and the copy key over a framed body (image 6 panels).
    #[default]
    Panel,
    /// Muted body only, the copy key at its top right.
    Bare,
}

/// The props of [`CodeBlock`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockProps {
    /// The code; lines split at line breaks.
    pub code: Prop<SharedString>,
    /// The file name in the header.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// What screen readers call the copy key.
    #[prop(default)]
    pub copy: Prop<SharedString>,
    /// Line numbers, from 1, set on the vermilion rail.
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

/// A code panel that narrows to the space left in a row, long lines scrolling sideways; lines fade in `FAST / 2` apart when it mounts, and the copy key copies the whole code.
#[component]
pub fn CodeBlock(props: CodeBlockProps, cx: Scope<CodeBlockEvent>) -> impl IntoElement {
    let panel = move || props.variant.get() == CodeBlockVariant::Panel;
    let wide = computed(move || {
        let longest = props.code.with(|c| c.split('\n').map(|l| measure(l, text::BODY)).fold(0.0_f32, f32::max));
        (longest + stroke::BORDER.0 + space::S6.0 + space::S2.0 + space::S3.0 + space::S2.0).ceil()
    });
    let line = move |row: ReadSignal<(usize, String)>, _: ReadSignal<usize>| {
        let n = row.with_untracked(|r| r.0) + 1;
        let lit = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
        let mut timing = Timing::new(motion::FAST, motion::OUT);
        timing.delay_ms = motion::FAST / 2.0 * n as f32;
        lit.timing_with(1.0, timing);
        let marked = move || props.marked.with(|m| m.contains(&(n as u32)));
        view()
            .flex_row()
            .bind_opacity(&lit)
            .bg(move || if marked() { color::muted() } else { AdaptiveColor::TRANSPARENT })
            .child(view().w(stroke::BORDER).flex_shrink(0.0).bg(move || if marked() { color::accent() } else { AdaptiveColor::TRANSPARENT }))
            .child(typeset(text(n.to_string()), text::BODY).w(space::S6).flex_shrink(0.0).pr(space::S2).text_right().text_color(color::muted_foreground))
            .child(typeset(text(move || SharedString::from(row.get().1)), text::BODY).flex_shrink(0.0).pl(space::S2).pr(space::S3).border_l(stroke::HAIRLINE).border_color(color::border).text_color(color::foreground))
    };
    let copier = move |quiet: bool| {
        copy_button()
            .value(props.code)
            .label(props.copy)
            .variant(if quiet { CopyButtonVariant::Quiet } else { CopyButtonVariant::Outline })
            .size(Size::Small)
            .on_copy(move || cx.emit(CodeBlockEvent::Copy))
    };
    view()
        .flex_shrink(1.0)
        .min_w(space::S0)
        .min_h(auto())
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(move || if panel() { color::foreground() } else { color::border() })
        .overflow_hidden()
        .child(dynamic(move || {
            panel().then(|| {
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .h(size::PANEL_HEADER)
                    .px(space::S3)
                    .bg(color::inverse)
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap(space::S2)
                            .child(view().size(icon::INDICATOR * 2.0).rounded(radius::PILL).bg(color::inverse_accent))
                            .child(typeset(text(props.title), text::LABEL).text_color(color::inverse_foreground)),
                    )
                    .child(copier(false))
            })
        }))
        .child(
            view()
                .relative()
                .py(space::S3)
                .bg(move || if panel() { color::card() } else { color::muted() })
                .child(
                    scroll().horizontal().w_full().child(
                        view()
                            .w_full()
                            .min_w(move || px(wide.get()))
                            .child(each(move || props.code.with(|c| c.split('\n').map(str::to_string).enumerate().collect::<Vec<_>>()), |row: &(usize, String)| row.clone(), line)),
                    ),
                )
                .child(dynamic(move || (!panel()).then(|| view().absolute().top(space::S1).right(space::S1).child(copier(true))))),
        )
}
