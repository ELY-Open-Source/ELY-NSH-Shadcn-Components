//! 0161 LogViewer: a long log filtered by level and text that follows new lines (reference image 6 console, image 4 status column).

use nsh_core::prelude::*;

use crate::{
    Size, search_field, segmented_control,
    styled::text::typeset,
    toggle_button,
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`LogViewer`]; `console` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LogViewerVariant {
    /// A framed console under an ink toolbar, line numbers in a gutter.
    #[default]
    Console,
    /// Open lines under a plain toolbar, no gutter.
    Bare,
}

/// The props of [`LogViewer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LogViewerProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The lines, oldest first, each `LEVEL: message`.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// The filter field's hint.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The level filters; the first shows every line, the rest match a line's level.
    #[prop(default)]
    pub levels: Prop<Vec<SharedString>>,
    /// The follow key's label while it keeps the newest line in view.
    #[prop(default)]
    pub follow: Prop<SharedString>,
    /// The follow key's label while the view holds still.
    #[prop(default)]
    pub paused: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LogViewerVariant>,
}

/// A line's level and message: single-word `LEVEL: message` or `[LEVEL] message`.
fn split(line: &str) -> (&str, &str) {
    if let Some((head, rest)) = line.split_once(": ") {
        if !head.is_empty() && !head.chars().any(char::is_whitespace) {
            return (head, rest);
        }
    }
    if let Some((head, rest)) = line.strip_prefix('[').and_then(|s| s.split_once("] ")) {
        if !head.is_empty() && !head.chars().any(char::is_whitespace) {
            return (head, rest);
        }
    }
    ("", line)
}

/// A console: error lines carry a red edge, warnings a vermilion one; following scrolls each new line in.
#[component]
pub fn LogViewer(props: LogViewerProps) -> impl IntoElement {
    let filter = signal(String::new());
    let level = signal(0_u32);
    let following = signal(true);
    let bare = move || props.variant.get() == LogViewerVariant::Bare;
    let shown = computed(move || {
        let want = props.levels.with(|l| if level.get() == 0 { None } else { l.get(level.get() as usize).map(|s| s.to_lowercase()) });
        let needle = filter.get().to_lowercase();
        props.lines.with(|lines| {
            lines
                .iter()
                .enumerate()
                .filter(|(_, l)| want.as_ref().is_none_or(|w| split(l).0.to_lowercase() == *w) && (needle.is_empty() || l.to_lowercase().contains(&needle)))
                .map(|(i, _)| i)
                .collect::<Vec<_>>()
        })
    });
    let rows = element_ref();
    effect(move || {
        let count = shown.with(Vec::len);
        if following.get() && count > 0 {
            rows.scroll_to_end(!reduce_motion());
        }
    });
    let lines = list(move || shown.with(Vec::len), move |at| {
        let source = move || shown.with(|s| s.get(at.index()).copied()).unwrap_or_default();
        let line = move || props.lines.with(|l| l.get(source()).cloned().unwrap_or_default());
        let tag = move || split(&line()).0.to_uppercase();
        let edge = move || match tag().as_str() {
            "ERROR" => color::destructive(),
            "WARN" => color::primary(),
            _ => AdaptiveColor::TRANSPARENT,
        };
        view()
            .accessible(true)
            .label(line)
            .flex_row()
            .items_start()
            .gap(space::S2)
            .min_h(size::CONTROL_SMALL)
            .px(space::S2)
            .border_l(stroke::BORDER)
            .border_color(edge)
            .child(typeset(text(move || format!("{:06}", source() + 1)), text::CAPTION).text_color(color::muted_foreground).style_when(bare, |s| s.hidden()))
            .child(typeset(text(tag), text::CAPTION).min_w(space::S12).flex_shrink(0.0).number_of_lines(1).text_color(move || if tag() == "DEBUG" { color::muted_foreground() } else { color::foreground() }))
            .child(typeset(text(move || split(&line()).1.to_string()), text::BODY).flex_1().min_w(space::S0).text_color(color::foreground))
    })
    .estimated_item_size(size::CONTROL_SMALL)
    .element_ref(&rows)
    .h(size::CONTROL * 8.0)
    .w_full();
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .rounded(move || if bare() { radius::NONE } else { radius::MD })
        .border(move || if bare() { space::S0 } else { stroke::BORDER })
        .border_color(color::foreground)
        .bg(color::card)
        .overflow_hidden()
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(space::S2)
                .p(space::S2)
                .bg(move || if bare() { color::card() } else { color::foreground() })
                .border_b(stroke::BORDER)
                .border_color(color::foreground)
                .child(view().flex_1().min_w(size::CONTROL * 5.0).child(search_field().label(props.placeholder).placeholder(props.placeholder).value(move || SharedString::from(filter.get())).size(Size::Small).on_change(move |t: &String| filter.set(t.clone()))))
                .child(segmented_control().label(props.label).items(props.levels).value(level).size(Size::Small).on_change(move |i: &u32| level.set(*i)))
                .child(
                    toggle_button()
                        .label(move || if following.get() { props.follow.get() } else { props.paused.get() })
                        .pressed(following)
                        .size(Size::Small)
                        .on_change(move |on: &bool| following.set(*on)),
                ),
        )
        .child(lines)
}
