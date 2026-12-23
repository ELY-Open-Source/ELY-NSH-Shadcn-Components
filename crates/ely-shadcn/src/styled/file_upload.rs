//! 0245 FileUpload: a button that asks for files over the chosen ones, each with its size and a remove button; a file over the limit says so.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_height,
    motion::animate,
    styled::{
        button::{ButtonVariant, button, face, height},
        file_list::{boxed, file_name, glyph},
        icon::{IconGlyph, IconVariant, icon},
        icon_button::{IconButtonVariant, icon_button},
        text::typeset,
        text_field::{caption, hint_line},
    },
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of a [`FileUpload`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FileUploadVariant {
    /// The button beside its hint, and a row per file.
    #[default]
    Default,
    /// One field that names what was chosen.
    Compact,
}

/// The props of [`FileUpload`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FileUploadProps {
    /// The label above the button.
    pub label: Prop<SharedString>,
    /// The chosen files' names.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each file's size in bytes, in the same order; one that is missing or no size shows none.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// The largest file taken, in bytes; 0 takes any.
    #[prop(default)]
    pub limit: Prop<f64>,
    /// The texts, in order: the button, nothing chosen, the hint, remove (`{name}`), too large (`{name}`, `{limit}`), the count (`{n}`), the size units split on `" | "`; a button without its text is not shown.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FileUploadVariant>,
    /// The button's height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`FileUpload`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FileUploadEvent {
    /// The button was pressed: the app opens the system's picker.
    Choose,
    /// A file's remove button was pressed: its index.
    #[args(index)]
    Remove(u32),
}

/// How many of a unit make one of the next.
const KILO: f64 = 1024.0;

/// The largest size that shows: past it an f64 skips whole numbers.
const MOST: f64 = 9_007_199_254_740_992.0;

/// Text `at` of a component's `labels`; empty when it is not given.
pub(crate) fn word(labels: Prop<Vec<SharedString>>, at: usize) -> SharedString {
    labels.with(|l| l.get(at).cloned().unwrap_or_default())
}

/// `control` while `name` says something: a control without a name is not there.
pub(crate) fn named<E: IntoElement>(name: impl Fn() -> SharedString + 'static, control: impl Fn() -> E + 'static) -> AnyElement {
    when(move || !name().is_empty(), control).into_element()
}

/// `template` with each `{key}` of `values` filled in at once, so that a value that looks like a placeholder stays as it is.
pub(crate) fn fill(template: &str, values: &[(&str, &str)]) -> SharedString {
    let mut filled = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(at) = rest.find('{') {
        let (before, from) = rest.split_at(at);
        filled.push_str(before);
        let found = values.iter().find_map(|(key, value)| Some((value, from[1..].strip_prefix(key)?.strip_prefix('}')?)));
        let (value, after) = found.map_or(("{", &from[1..]), |(value, after)| (*value, after));
        filled.push_str(value);
        rest = after;
    }
    filled.push_str(rest);
    filled.into()
}

/// `n` as a size in bytes; none for what is no number, under 0 or past [`MOST`].
pub(crate) fn sized(n: f64) -> Option<f64> {
    (0.0..=MOST).contains(&n).then_some(n.abs())
}

/// The sizes of the first `count` files as one, as [`sized`] takes each; none when none of them is a size.
pub(crate) fn total(sizes: &[f64], count: usize) -> Option<f64> {
    sizes.iter().take(count).filter_map(|n| sized(*n)).reduce(|a, b| (a + b).min(MOST))
}

/// `n` bytes in the largest of `units` that keeps it at or over 1, one decimal past bytes; the units go up from bytes, split on `" | "`; empty for what is no size and without units.
pub(crate) fn bytes(n: f64, units: &str) -> String {
    let Some(mut left) = sized(n).filter(|_| !units.is_empty()) else { return String::new() };
    let mut names = units.split(" | ").peekable();
    let mut unit = names.next().unwrap_or_default();
    let (mut shown, mut places) = (left.round(), 0);
    // The unit changes after rounding: what reads as 1024 of one is 1.0 of the next.
    while shown >= KILO && names.peek().is_some() {
        left /= KILO;
        (shown, places) = ((left * 10.0).round() / 10.0, 1);
        unit = names.next().unwrap_or_default();
    }
    format!("{shown:.places$} {unit}")
}

/// `element` fading in over `BASE` as it is made.
fn arriving(element: View) -> View {
    let shown = animated_value(0.0);
    animate(&shown, 1.0, motion::BASE, motion::OUT);
    element.bind_opacity(&shown)
}

/// A field for files; the app shows the picker and keeps the list.
#[component]
pub fn FileUpload(props: FileUploadProps, cx: Scope<FileUploadEvent>) -> impl IntoElement {
    let word = move |at: usize| word(props.labels, at);
    let compact = move || props.variant.get() == FileUploadVariant::Compact;
    let count = move || props.files.with(Vec::len);
    let size_of = move |i: usize| props.sizes.with(|s| s.get(i).copied()).and_then(sized);
    let shown = move |n: f64| bytes(n, &word(6));
    let over = move |i: usize| props.limit.get() > 0.0 && size_of(i).is_some_and(|n| n > props.limit.get());
    let fault = move |file: &str| fill(&word(4), &[("name", file), ("limit", &shown(props.limit.get()))]);
    let chosen = move || SharedString::from(word(5).replace("{n}", &count().to_string()));
    let choose = move || cx.emit(FileUploadEvent::Choose);
    let quiet = |e: Text| typeset(e, text::BODY).tabular_nums().text_color(color::muted_foreground);
    let row = move |file: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let wrong = move || over(index.get());
        let line = view()
            .flex_row()
            .items_center()
            .gap(space::S3)
            .min_h(touch_height(space::S10))
            .pl(space::S3)
            .pr(space::S1_5)
            .child(
                icon()
                    .glyph(Prop::bind(move || if wrong() { IconGlyph::Alert } else { file.with(|f| glyph(f)) }))
                    .variant(Prop::bind(move || if wrong() { IconVariant::Destructive } else { IconVariant::Muted }))
                    .size(Size::Small),
            )
            .child(file_name(file, text::BODY).flex_1())
            .child(quiet(text(move || SharedString::from(size_of(index.get()).map(shown).unwrap_or_default())).number_of_lines(1)))
            .child(named(
                move || word(3),
                move || {
                    icon_button()
                        .glyph(IconGlyph::Close)
                        .label(Prop::bind(move || SharedString::from(word(3).replace("{name}", &file.get()))))
                        .variant(IconButtonVariant::Ghost)
                        .size(Size::Small)
                        .on_press(move || cx.emit(FileUploadEvent::Remove(index.get_untracked() as u32)))
                },
            ));
        let message = move || {
            typeset(text(move || fault(&file.get())), text::BODY)
                .role(AccessibilityRole::Alert)
                .pl(space::S3 * 2.0 + size::ICON_SMALL)
                .pr(space::S3)
                .pb(space::S2)
                .text_color(color::destructive)
        };
        arriving(view())
            .border_b(move || if index.get() + 1 < count() { stroke::BORDER } else { space::S0 })
            .border_color(color::border)
            .child(line)
            .child(when(wrong, message))
    };
    let full = move || {
        let target = named(
            move || word(0),
            move || button().label(Prop::bind(move || word(0))).icon(IconGlyph::Upload).variant(ButtonVariant::Outline).size(props.size).on_press(choose),
        );
        let hint = quiet(text(move || word(2))).max_w(relative(1.0));
        view()
            .gap(space::S3)
            .child(view().flex_row().flex_wrap().items_center().gap(space::S3).child(target).child(hint))
            .child(when(move || count() > 0, move || boxed(each(props.files, SharedString::clone, row)).role(AccessibilityRole::List).label(props.label)))
    };
    let field = move || {
        let summary = move || match count() {
            0 => word(1),
            1 => props.files.with(|f| f[0].clone()),
            _ => chosen(),
        };
        let target = move || {
            let field = nsh_base::button()
                .on_press(choose)
                .flex_row()
                .items_center()
                .gap(space::S2)
                .h(move || touch_height(height(props.size.get())))
                .px(space::S3);
            face(field, || ButtonVariant::Outline)
                .child(icon().glyph(IconGlyph::Upload).size(Size::Small))
                .child(text(move || word(0)).number_of_lines(1))
                .child(file_name(summary, text::BODY).flex_1().text_color(color::muted_foreground))
        };
        view()
            .gap(space::S2)
            .child(when(move || !word(0).is_empty(), target).otherwise(move || file_name(summary, text::BODY)))
            .child(dynamic(move || {
                let line = |(_, file): (usize, &SharedString)| hint_line(text(fault(file)), Prop::from(true)).role(AccessibilityRole::Alert);
                props.files.with(|f| f.iter().enumerate().filter(|(i, _)| over(*i)).map(line).collect::<Vec<_>>())
            }))
    };
    let head = view()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(space::S4)
        .child(caption(text(props.label).number_of_lines(1)).flex_shrink(1.0))
        .child(when(move || !compact() && count() > 0, move || quiet(text(chosen).number_of_lines(1))));
    view().gap(space::S2).child(head).child(when(compact, field).otherwise(full))
}
