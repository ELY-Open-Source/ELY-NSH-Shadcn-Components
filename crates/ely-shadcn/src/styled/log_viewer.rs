//! 0161 LogViewer: a log filtered by level and text that follows its newest line until you scroll back.

use nsh_core::{element::ScrollEvent, prelude::*};

use crate::{
    Size, search_field, segmented_control,
    styled::{
        data_table::frame,
        diff_viewer::uncaptioned,
        icon::{IconGlyph, IconVariant, icon, side},
        look::{named, says},
        search_field::forget,
        text::{measure, typeset},
    },
    toggle_button,
    tokens::{color, opacity, radius, size, space, stroke, text},
};

/// The look of a [`LogViewer`]; `console` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LogViewerVariant {
    /// A bordered panel, each line's number before it.
    #[default]
    Console,
    /// The toolbar and the lines alone, no numbers.
    Bare,
}

/// The props of [`LogViewer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LogViewerProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The lines, oldest first, each `LEVEL: message` or `[LEVEL] message`, with a time before it if there is one (`14:02:05 INFO: message`).
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Shown in the search field while it is empty; screen readers name the field by it.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// What screen readers call the button that empties the search field.
    #[prop(default)]
    pub clear: Prop<SharedString>,
    /// The level filters: the first shows every line, the others those of the level they name, whatever its case.
    #[prop(default)]
    pub levels: Prop<Vec<SharedString>>,
    /// The toggle's label while the newest line is kept in view.
    #[prop(default)]
    pub follow: Prop<SharedString>,
    /// The toggle's label while the view holds still.
    #[prop(default)]
    pub paused: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LogViewerVariant>,
}

/// The height of the lines in view.
const HEIGHT: Points = px(size::CONTROL_SMALL.0 * 9.0);

/// The least width of the search field, and of a message beside its time and level; it goes under them where there is less.
const ROOM: Points = px(space::S16.0 * 3.5);

/// The least of a wide level that shows, beside a time that takes the rest.
const LEVEL: f32 = space::S16.0 * 1.5;

/// Whether `word` reads as a time or a date: digits held together by colons, dashes, dots and the letters of ISO 8601.
fn is_time(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_digit()) && word.contains([':', '-']) && word.chars().all(|c| c.is_ascii_digit() || matches!(c, ':' | '-' | '.' | ',' | '+' | 'T' | 'Z'))
}

/// A line's time, level and message; what it lacks is empty.
fn split(line: &str) -> (&str, &str, &str) {
    let mut end = 0;
    while let Some((word, _)) = line[end..].split_once(' ').filter(|(word, _)| is_time(word)) {
        end += word.len() + 1;
    }
    let (time, rest) = (line[..end].trim_end(), &line[end..]);
    let level_like = |level: &str| !level.is_empty() && !level.contains(char::is_whitespace);
    let parts = [rest.split_once(": "), rest.strip_prefix('[').and_then(|r| r.split_once("] "))];
    match parts.into_iter().flatten().find(|(level, _)| level_like(level)) {
        Some((level, message)) => (time, level, message),
        None => (time, "", rest),
    }
}

/// The glyph and the color of a level; other words have neither.
fn mark(level: &str) -> Option<(IconGlyph, Option<fn() -> AdaptiveColor>)> {
    match level.to_ascii_lowercase().as_str() {
        "error" | "fatal" => Some((IconGlyph::Alert, Some(color::destructive))),
        "warn" | "warning" => Some((IconGlyph::Warning, Some(color::warning))),
        "info" => Some((IconGlyph::Info, None)),
        "debug" | "trace" => Some((IconGlyph::Terminal, None)),
        _ => None,
    }
}

/// `word` in lower case with its first letter large.
fn sentence(word: &str) -> String {
    let word = word.to_lowercase();
    let mut rest = word.chars();
    rest.next().into_iter().flat_map(char::to_uppercase).collect::<String>() + rest.as_str()
}

/// Lines of errors and warnings stand on a tint of their color; scrolling back pauses, the toggle goes on.
#[component]
pub fn LogViewer(props: LogViewerProps) -> impl IntoElement {
    let filter = signal(String::new());
    forget(filter, move || props.placeholder.get());
    let level = signal(0_u32);
    let following = signal(true);
    let bare = move || props.variant.get() == LogViewerVariant::Bare;
    let shown = computed(move || {
        let want = props.levels.with(|l| if level.get() == 0 { None } else { l.get(level.get() as usize).filter(|s| says(s)).map(|s| s.to_lowercase()) });
        let needle = filter.with(|f| f.trim().to_lowercase());
        let passes = |line: &SharedString| want.as_ref().is_none_or(|w| split(line).1.to_lowercase() == *w) && (needle.is_empty() || line.to_lowercase().contains(&needle));
        props.lines.with(|lines| lines.iter().enumerate().filter(|(_, l)| passes(l)).map(|(i, _)| i).collect::<Vec<_>>())
    });
    let rows = element_ref();
    effect(move || {
        let count = shown.with(Vec::len);
        if following.get() && count > 0 {
            rows.scroll_to_end(!reduce_motion());
        }
    });
    // The level as the filters write it.
    let word = move |level: &str| props.levels.with(|l| l.iter().find(|w| w.eq_ignore_ascii_case(level)).map_or_else(|| sentence(level), ToString::to_string));
    let gutter = computed(move || (measure(&props.lines.with(Vec::len).to_string(), text::CODE) + stroke::BORDER.0).ceil());
    let level_w = computed(move || {
        let widest = props.lines.with(|l| l.iter().map(|line| split(line).1).collect::<std::collections::BTreeSet<_>>().into_iter().map(|l| measure(&word(l), text::CODE)).fold(0.0, f32::max));
        (widest + (space::S1_5 + side(Size::Small) + stroke::BORDER).0).ceil()
    });
    let row = move |at: Position| {
        let source = move || shown.with(|s| s.get(at.index()).copied()).unwrap_or_default();
        let line = move || props.lines.with(|l| l.get(source()).cloned().unwrap_or_default());
        let level = move || split(&line()).1.to_string();
        let tone = move || mark(&level()).and_then(|(_, tone)| tone).map(|tone| tone());
        let code = |words: Text| typeset(words, text::CODE);
        let head = view()
            .flex_row()
            .max_w(relative(1.0))
            .gap(space::S3)
            .text_color(color::muted_foreground)
            .child(code(text(move || (source() + 1).to_string())).w(move || px(gutter.get())).flex_shrink(0.0).text_right().style_when(bare, |s| s.hidden()))
            .child(dynamic(move || {
                let time = split(&line()).0.to_string();
                (!time.is_empty()).then(|| code(text(time)).number_of_lines(1).flex_shrink(1.0))
            }))
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S1_5)
                    .w(move || px(level_w.get()))
                    .min_w(move || px(level_w.get().min(LEVEL)))
                    .flex_shrink(1.0)
                    .text_color(move || tone().unwrap_or_else(color::muted_foreground))
                    .child(dynamic(move || mark(&level()).map(|(glyph, _)| icon().glyph(glyph).size(Size::Small))))
                    .child(code(text(move || word(&level()))).number_of_lines(1).flex_shrink(1.0))
                    .style_when(move || level().is_empty(), |s| s.hidden()),
            );
        view()
            .accessible(true)
            .label(line)
            .flex_row()
            .flex_wrap()
            .gap_x(space::S3)
            .px(space::S4)
            .py(space::S1)
            .bg(move || tone().map_or(AdaptiveColor::TRANSPARENT, |c| c.opacity(opacity::TINT)))
            .child(head)
            .child(view().flex_1().basis(ROOM).child(named(move || split(&line()).2.to_string().into(), move || code(text(move || split(&line()).2.to_string())).text_color(color::foreground))))
    };
    let at = signal((0.0_f32, 0.0_f32));
    let lines = list(move || shown.with(Vec::len), row)
        .estimated_item_size(text::CODE.line_height + space::S1 * 2.0)
        .element_ref(&rows)
        .initial_scroll_at_end()
        .empty(view().h(HEIGHT).items_center().justify_center().child(icon().glyph(IconGlyph::Search).variant(IconVariant::Muted)))
        .on_scroll(move |e: &ScrollEvent| {
            let (before, tall) = at.get_untracked();
            let now = (e.offset.y.0, e.content_size.height.0);
            at.set(now);
            // The lines are the same and moved down: only a hand does that.
            if now.1 == tall && now.0 < before - stroke::LINE.0 {
                following.set(false);
            }
        })
        .h(HEIGHT)
        .w_full();
    // One word alone names the button in both states.
    let state = move || {
        let (now, other) = if following.get() { (props.follow.get(), props.paused.get()) } else { (props.paused.get(), props.follow.get()) };
        if says(&now) { now } else { other }
    };
    let toggle = move || toggle_button()
        .label(state)
        .icon(move || Some(if following.get() { IconGlyph::Pause } else { IconGlyph::Play }))
        .pressed(following)
        .size(Size::Small)
        .on_change(move |on: &bool| following.set(*on));
    let search = move || view().flex_1().basis(ROOM).child(search_field().label(props.placeholder).placeholder(props.placeholder).clear(props.clear).value(move || SharedString::from(filter.get())).size(Size::Small).on_change(move |t: &String| filter.set(t.clone())));
    let levels = move || uncaptioned(segmented_control().label(props.label).items(props.levels).value(level).size(Size::Small).on_change(move |i: &u32| level.set(*i)));
    let leveled = move || props.levels.with(|l| l.iter().any(|l| says(l)));
    let end = move || view().flex_row().flex_wrap().flex_grow(1.0).max_w(relative(1.0)).items_center().justify_between().gap(space::S2).child(when(leveled, levels)).child(named(state, move || view().max_w(relative(1.0)).child(toggle())));
    let toolbar = move || view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(space::S2)
        .p(space::S2)
        .border_b(stroke::BORDER)
        .border_color(color::border)
        .child(named(move || props.placeholder.get(), search))
        .child(when(move || leveled() || says(&state()), end));
    frame(view())
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .style_when(bare, |s| s.border(space::S0).rounded(radius::NONE).bg(|| AdaptiveColor::TRANSPARENT))
        .child(when(move || props.placeholder.with(|p| says(p)) || leveled() || says(&state()), toolbar))
        .child(lines)
}
