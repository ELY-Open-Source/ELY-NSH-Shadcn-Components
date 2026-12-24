//! 0255 RichTextEditor: a page of formatted text with a bar of format buttons, each on while the selection carries its format.

use std::collections::BTreeMap;

use nsh_base::rich_editor::{
    commands::CommandRegistry,
    extensions::starter,
    formats::MarkdownFormat,
    model::{Fragment, Node, Schema},
    state::{EditorState, EditorStateConfig},
    view::{EditorSession, NodeViews, PartStyles, RichEditor, RichEditorApi, RichEditorStyles, rich_editor},
};
use nsh_core::{
    SvgPaint,
    canvas::{LineCap, LineJoin},
    element::{Style, StyleRefinement},
    prelude::*,
};
use serde_json::{Value, json};

use crate::{
    adaptive::touch_height,
    styled::{
        button::{ButtonVariant, face},
        look::{named, ringed, says},
        text::typeset,
        text_field::caption,
    },
    tokens::{TypeStyle, color, icon, radius, shadow, size, space, stroke, text},
};

/// The look of a [`RichTextEditor`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum RichTextEditorVariant {
    /// The format buttons in a bar over the page.
    #[default]
    Default,
    /// The format buttons on a raised bar floating over the foot of the page.
    Floating,
}

/// The props of [`RichTextEditor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RichTextEditorProps {
    /// The heading above the editor; screen readers name the page and its buttons by it.
    pub label: Prop<SharedString>,
    /// The first text, a paragraph per line, with Markdown for headings, lists, quotes and marks; the page keeps its edits from then on.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Shown on the empty page.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// What screen readers call the ten buttons: bold, italic, underline, strikethrough, heading 1, heading 2, bulleted list, quote, link, inline code.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The word count across from the heading, `{n}` the number; empty shows none.
    #[prop(default)]
    pub count: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<RichTextEditorVariant>,
}

/// What a [`RichTextEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RichTextEditorEvent {
    /// The text changed: its words, a line per block.
    Change(String),
}

/// Each button's outline on Lucide's grid, its command and the command's arguments; the link takes the selected words as its address.
const TOOLS: [(&str, &str, &str); 10] = [
    ("M6 12h9a4 4 0 0 1 0 8H7a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h7a4 4 0 0 1 0 8", "toggleMark", r#"{"name":"bold"}"#),
    ("M19 4h-9M14 20H5M15 4 9 20", "toggleMark", r#"{"name":"italic"}"#),
    ("M6 4v6a6 6 0 0 0 12 0V4M4 20h16", "toggleMark", r#"{"name":"underline"}"#),
    ("M16 4H9a3 3 0 0 0-2.83 4M14 12a4 4 0 0 1 0 8H6M4 12h16", "toggleMark", r#"{"name":"strike"}"#),
    ("M4 12h8M4 18V6M12 18V6M17 12l3-2v8", "toggleNode", r#"{"name":"heading","toggleName":"paragraph","attrs":{"level":1}}"#),
    ("M4 12h8M4 18V6M12 18V6M21 18h-4c0-4 4-3 4-6 0-1.5-2-2.5-4-1", "toggleNode", r#"{"name":"heading","toggleName":"paragraph","attrs":{"level":2}}"#),
    ("M3 5h.01M3 12h.01M3 19h.01M8 5h13M8 12h13M8 19h13", "toggleList", r#"{"listName":"bulletList","itemName":"listItem"}"#),
    ("M17 5H3M21 12H8M21 19H8M3 12v7", "toggleWrap", r#"{"name":"blockquote"}"#),
    ("M9 17H7A5 5 0 0 1 7 7h2M15 7h2a5 5 0 1 1 0 10h-2M8 12h8", "toggleMark", r#"{"name":"link"}"#),
    ("M16 18l6-6-6-6M8 6l-6 6 6 6", "toggleMark", r#"{"name":"code"}"#),
];

/// The buttons a divider stands before.
const GROUPS: [usize; 3] = [4, 6, 8];

/// The heading buttons, on only at their own level, the list's and the link's.
const HEADINGS: std::ops::RangeInclusive<usize> = 4..=5;
const LIST: usize = 6;
const LINK: usize = 8;

/// An outline on Lucide's grid the icon set has no glyph for, 16 pt in the text color around it.
pub(crate) fn outline(path: &'static str) -> CanvasView {
    canvas(move || {
        let scale = size::ICON_SMALL.0 / icon::PATH_GRID;
        Painter::new().scale(scale, scale).line_width(icon::STROKE).line_cap(LineCap::Round).line_join(LineJoin::Round).stroke_style_from_view(SvgPaint::CurrentColor).stroke_svg(path)
    })
    .size(size::ICON_SMALL)
    .flex_shrink_0()
}

/// A square toolbar button that stays on: quiet until a pointer is on it, shaded and outlined while on.
pub(crate) fn tool(on: impl Fn() -> bool + Copy + 'static) -> nsh_base::ToggleElement {
    face(nsh_base::toggle(), || ButtonVariant::Ghost)
        .pressed(on)
        .size(touch_height(size::CONTROL_SMALL))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .text_color(move || if on() { color::accent_foreground() } else { color::muted_foreground() })
        .style_when(on, |s| s.bg(color::accent).border_color(color::primary))
}

/// The hairline between two groups of a toolbar.
pub(crate) fn divider() -> View {
    view().w(stroke::BORDER).h(space::S4).mx(space::S1).flex_shrink_0().self_center().bg(color::border)
}

/// A style from tokens, for the parts of NSH's editors.
pub(crate) fn part(look: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Style {
    look(StyleRefinement::default()).into()
}

/// Sets `style`'s face, weight, size and line height, as [`typeset`] does an element's.
fn set(s: StyleRefinement, style: TypeStyle) -> StyleRefinement {
    s.font_family(style.font).font_weight(FontWeight(style.weight)).text_size(style.size).line_height(style.line_height)
}

/// The page's typography: its headings, lists, quotes, code and marks.
fn styles() -> RichEditorStyles {
    let bold = FontWeight(text::TITLE.weight);
    let nodes = [
        ("paragraph", part(|s| s.mb(space::S1))),
        ("heading", part(|s| set(s, text::TITLE).mt(space::S1).mb(space::S1))),
        ("heading[level=1]", part(|s| set(s, text::H2))),
        ("bulletList", part(|s| s.pl(space::S5).mb(space::S1))),
        ("orderedList", part(|s| s.pl(space::S5).mb(space::S1))),
        ("blockquote", part(|s| s.my(space::S1).pt(space::S1).pl(space::S3).border_l(stroke::LINE).border_color(color::border).text_color(color::muted_foreground))),
        ("codeBlock", part(|s| set(s, text::CODE).my(space::S1).p(space::S3).rounded(radius::MD).bg(color::muted))),
        ("horizontalRule", part(|s| s.h(stroke::BORDER).my(space::S2).bg(color::border))),
    ];
    let marks = [
        ("bold", part(|s| s.font_weight(bold))),
        ("italic", part(|s| s.italic())),
        ("underline", part(|s| s.underline())),
        ("strike", part(|s| s.line_through())),
        ("link", part(|s| s.underline().underline_offset(space::S1).font_weight(FontWeight(text::LABEL.weight)))),
        ("code", part(|s| s.font_family(text::CODE.font).text_size(text::CODE.size).bg(color::muted))),
    ];
    let named = |list: Vec<(&str, Style)>| Some(PartStyles(list.into_iter().map(|(name, style)| (name.to_string(), style)).collect::<BTreeMap<_, _>>()));
    let mut styles = RichEditorStyles::default();
    styles.nodes = named(nodes.into());
    styles.marks = named(marks.into());
    styles
}

/// What makes `line` part of a list or a quote with the lines like it around it.
fn marker(line: &str) -> Option<char> {
    let digits = line.trim_start_matches(|c: char| c.is_ascii_digit());
    match line.chars().next()? {
        mark @ ('-' | '*' | '>') if line[1..].starts_with(' ') => Some(mark),
        '0'..='9' if digits.starts_with(". ") => Some('.'),
        _ => None,
    }
}

/// `value` as a document: a paragraph per line, Markdown read for the rest.
fn document(schema: &Schema, value: &str) -> Node {
    let lines: Vec<&str> = value.lines().collect();
    let blank = || schema.node_from_json(&json!({"type": "paragraph"})).expect("the starter schema has empty paragraphs");
    let blocks = lines.chunk_by(|a, b| marker(a).is_some() && marker(a) == marker(b)).fold(Fragment::empty(), |all, lines| {
        let source = lines.join("\n");
        match MarkdownFormat::default().parse_fragment(schema, &source) {
            Ok(read) if !source.is_empty() => all.append(&read),
            _ => all.add_to_end(blank()),
        }
    });
    let blocks = if blocks.child_count() == 0 { blocks.add_to_end(blank()) } else { blocks };
    schema.node("doc", None, blocks, vec![]).expect("the starter schema has a document")
}

/// A session of the starter schema holding `value`.
fn session(value: &str) -> EditorSession {
    let schema = starter::schema();
    let (doc, plugins) = (document(&schema, value), starter::plugins(&schema));
    let state = EditorState::create(EditorStateConfig::new(schema).doc(doc).plugins(plugins)).expect("the starter schema and plugins make a state");
    EditorSession::new(state, NodeViews::new())
}

/// The arguments of button `index`, the selected words standing in for the link's address.
fn arguments(index: usize, selected: &str) -> Value {
    let mut args: Value = serde_json::from_str(TOOLS[index].2).expect("the buttons' arguments are JSON");
    if index == LINK {
        args["attrs"] = json!({ "href": selected });
    }
    args
}

/// A press on a button formats the selection and gives the focus back to the page; Left and Right move between the buttons.
#[component]
pub fn RichTextEditor(props: RichTextEditorProps, cx: Scope<RichTextEditorEvent>) -> impl IntoElement {
    let floating = move || props.variant.get() == RichTextEditorVariant::Floating;
    let editor = session(&props.value.get_untracked());
    let tick = signal(0_u32);
    let page = component_ref::<RichEditor>();
    let read = {
        let editor = editor.clone();
        move || {
            let state = editor.state();
            let doc = state.doc();
            doc.text_between(0, doc.content().size(), Some("\n"), None)
        }
    };
    let words = signal(read().split_whitespace().count());
    let active = {
        let editor = editor.clone();
        move |index: usize| {
            tick.get();
            let args = arguments(index, "");
            let name = if index == LIST { "bulletList" } else { args["name"].as_str().unwrap_or_default() };
            let attrs = args["attrs"].as_object().filter(|_| HEADINGS.contains(&index)).map(|a| a.iter().map(|(k, v)| (k.clone(), v.clone())).collect());
            editor.is_active(Some(name), attrs)
        }
    };
    let run = {
        let editor = editor.clone();
        move |index: usize| {
            let schema = editor.state().schema().clone();
            let selected = {
                let state = editor.state();
                let chosen = state.selection();
                state.doc().text_between(chosen.from(), chosen.to(), Some(" "), None)
            };
            match CommandRegistry::builtin().make(TOOLS[index].1, &arguments(index, &selected), &schema) {
                Ok(command) => _ = editor.run(&command),
                Err(e) => log::error!(target: "ely::rich_text", "button {index} has no command: {e}"),
            }
            tick.update(|n| *n += 1);
            if let Some(api) = page.api::<RichEditorApi>() {
                api.focus();
            }
        }
    };
    let bar = move || {
        let buttons = (0..TOOLS.len()).flat_map(|index| {
            let on = computed({
                let active = active.clone();
                move || active(index)
            });
            let run = run.clone();
            let name = move || props.names.with(|n| n.get(index).filter(|w| says(w)).cloned().unwrap_or_default());
            let button = move || {
                let run = run.clone();
                tool(move || on.get()).accessibility_label(move || Some(name())).on_change(move |_: &bool| run(index)).child(outline(TOOLS[index].0))
            };
            [GROUPS.contains(&index).then(|| named(name, divider)), Some(named(name, button))]
        });
        scroll().horizontal().child(nsh_base::toolbar().accessibility_label(move || Some(props.label.get())).p(space::S1).gap(space::S0_5).children(buttons.flatten().collect::<Vec<_>>()))
    };
    let focused = signal(false);
    let paper = rich_editor()
        .editor(Some(editor))
        .component_ref(&page)
        .styles(styles())
        .placeholder(move || Some(props.placeholder.get()))
        .accessibility_label(move || Some(props.label.get()))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_change(move |_: &_| {
            let now = read();
            words.set(now.split_whitespace().count());
            tick.update(|n| *n += 1);
            cx.emit(RichTextEditorEvent::Change(now));
        })
        .on_selection_change(move |_: &_| tick.update(|n| *n += 1))
        .h(space::S16 * 3.5)
        .px(space::S4)
        .py(space::S3)
        .font_family(text::BODY.font)
        .text_size(text::BODY.size)
        .line_height(text::BODY.line_height)
        .text_color(color::card_foreground);
    let docked = bar.clone();
    let raised = move || {
        view().items_center().px(space::S3).pb(space::S3).child(
            view().max_w(relative(1.0)).rounded(radius::LG).border(stroke::BORDER).border_color(color::border).bg(color::popover).shadow(shadow::MD).overflow_hidden().child(bar()),
        )
    };
    view()
        .w_full()
        .gap(space::S2)
        .child(
            view()
                .flex_row()
                .items_end()
                .justify_between()
                .gap(space::S4)
                .child(caption(text(props.label).number_of_lines(1)).flex_shrink(1.0))
                .child(dynamic(move || {
                    let count = move || SharedString::from(props.count.with(|c| c.replace("{n}", &words.get().to_string())));
                    props.count.with(|c| says(c)).then(|| typeset(text(count).number_of_lines(1), text::CAPTION).flex_shrink(1.0).tabular_nums().text_color(color::muted_foreground))
                })),
        )
        .child(
            view()
                .rounded(radius::LG)
                .border(stroke::BORDER)
                .border_color(color::input)
                .bg(color::card)
                .overflow_hidden()
                .style_when(move || focused.get(), ringed)
                .child(when(move || !floating(), move || view().border_b(stroke::BORDER).border_color(color::border).child(docked())))
                .child(paper)
                .child(when(floating, raised)),
        )
}
