//! 0255 RichTextEditor: a page of formatted text under a row of format keys; the keys light while the selection carries their format (reference image 3 TEXTFIELD box, image 10 key rows).

use nsh_base::rich_editor::{
    commands::CommandRegistry,
    extensions::starter,
    state::{EditorState, EditorStateConfig},
    view::{EditorSession, NodeViews, rich_editor},
};
use nsh_core::{TransformKind, prelude::*};
use serde_json::{Value, json};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{text::typeset, text_field::caption},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`RichTextEditor`]; `docked` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum RichTextEditorVariant {
    /// Bone keys docked over the page.
    #[default]
    Docked,
    /// An ink key bar under the page.
    Floating,
}

/// The props of [`RichTextEditor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RichTextEditorProps {
    /// The label above the editor, shown upper case; screen readers name the page by it.
    pub label: Prop<SharedString>,
    /// The first text, a paragraph per line; the page keeps its edits from then on.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Shown on the empty page.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The ten key labels, in the order bold, italic, underline, strike, heading 1, heading 2, list, quote, link, code.
    #[prop(default)]
    pub tools: Prop<Vec<SharedString>>,
    /// What screen readers call each key, in the order of `tools`.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The word count (`{n}`).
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

/// The command of each key and its arguments; LINK takes the selected words as the address.
const TOOLS: [(&str, &str); 10] = [
    ("toggleMark", r#"{"name":"bold"}"#),
    ("toggleMark", r#"{"name":"italic"}"#),
    ("toggleMark", r#"{"name":"underline"}"#),
    ("toggleMark", r#"{"name":"strike"}"#),
    ("toggleNode", r#"{"name":"heading","toggleName":"paragraph","attrs":{"level":1}}"#),
    ("toggleNode", r#"{"name":"heading","toggleName":"paragraph","attrs":{"level":2}}"#),
    ("toggleList", r#"{"listName":"bulletList","itemName":"listItem"}"#),
    ("toggleWrap", r#"{"name":"blockquote"}"#),
    ("toggleMark", r#"{"name":"link"}"#),
    ("toggleMark", r#"{"name":"code"}"#),
];

/// The keys' groups, by their first key.
const GROUPS: [usize; 4] = [0, 4, 6, 8];

/// A session of the starter schema holding `value`, a paragraph per line.
fn session(value: &str) -> EditorSession {
    let schema = starter::schema();
    let mut content: Vec<Value> = value.lines().map(|line| if line.is_empty() { json!({"type": "paragraph"}) } else { json!({"type": "paragraph", "content": [{"type": "text", "text": line}]}) }).collect();
    if content.is_empty() {
        content.push(json!({"type": "paragraph"}));
    }
    let doc = schema.node_from_json(&json!({"type": "doc", "content": content})).expect("paragraphs of text fit the starter schema");
    let plugins = starter::plugins(&schema);
    let state = EditorState::create(EditorStateConfig::new(schema).doc(doc).plugins(plugins)).expect("the starter schema and plugins make a state");
    EditorSession::new(state, NodeViews::new())
}

/// The arguments of key `index`, the selected words standing in for the link's address.
fn arguments(index: usize, selected: &str) -> Value {
    let mut args: Value = serde_json::from_str(TOOLS[index].1).expect("the key arguments are JSON");
    if index == 8 {
        args["attrs"] = json!({ "href": selected });
    }
    args
}

/// A rich text editor: a key's underline draws in while its format holds at the selection, a vermilion margin rule grows down the page while it edits, and the word count follows the text.
#[component]
pub fn RichTextEditor(props: RichTextEditorProps, cx: Scope<RichTextEditorEvent>) -> impl IntoElement {
    let floating = move || props.variant.get() == RichTextEditorVariant::Floating;
    let editor = session(&props.value.get_untracked());
    let tick = signal(0u32);
    let page = component_ref::<nsh_base::rich_editor::view::RichEditor>();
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
            let name = args.get("name").and_then(Value::as_str).unwrap_or("heading").to_string();
            let attrs = args.get("attrs").filter(|_| index == 4 || index == 5).and_then(Value::as_object).map(|a| a.iter().map(|(k, v)| (k.clone(), v.clone())).collect());
            let name = if index == 6 { "bulletList".to_string() } else { name };
            editor.is_active(Some(&name), attrs)
        }
    };
    let run = {
        let editor = editor.clone();
        move |index: usize| {
            let schema = editor.state().schema().clone();
            let selected = {
                let state = editor.state();
                let s = state.selection();
                state.doc().text_between(s.from(), s.to(), Some(" "), None)
            };
            match CommandRegistry::builtin().make(TOOLS[index].0, &arguments(index, &selected), &schema) {
                Ok(command) => {
                    editor.run(&command);
                }
                Err(e) => log::error!(target: "ely::rich_text", "key {index} has no command: {e}"),
            }
            tick.update(|n| *n += 1);
            if let Some(api) = page.api::<nsh_base::rich_editor::view::RichEditorApi>() {
                api.focus();
            }
        }
    };
    let focused = signal(false);
    let margin = animated_value(0.0);
    effect(move || animate(&margin, if focused.get() { 1.0 } else { 0.0 }, motion::SLOW, motion::OUT));
    let key = {
        let (active, run) = (active.clone(), run.clone());
        move |index: usize| {
            let lit = animated_value(0.0);
            let on = active.clone();
            effect(move || animate(&lit, if on(index) { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
            let on = active.clone();
            let run = run.clone();
            state_transition(
                nsh_base::toggle()
                    .accessibility_label(move || props.names.with(|n| n.get(index).cloned()))
                    .pressed(move || on(index))
                    .on_change(move |_: &bool| run(index))
                    .relative()
                    .min_w(touch_height(size::CONTROL))
                    .h(touch_height(size::CONTROL))
                    .px(space::S2)
                    .items_center()
                    .justify_center()
                    .rounded(radius::KEY)
                    .hover(|s| s.bg(color::muted))
                    .focus(|s| s.bg(color::ring))
                    .child(typeset(text(move || props.tools.with(|t| t.get(index).cloned().unwrap_or_default())), text::LABEL).text_color(move || if floating() { color::inverse_foreground() } else { color::foreground() }))
                    .child(view().absolute().left(space::S1).right(space::S1).bottom(space::S1).h(stroke::BORDER).bg(color::accent).origin_left().bind_transform(TransformKind::ScaleX, &lit)),
            )
        }
    };
    let bar = move || {
        let keys = key.clone();
        scroll().horizontal().child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S1)
                .p(space::S1)
                .accessible(true)
                .role(AccessibilityRole::Toolbar)
                .label(props.label)
                .children(GROUPS.iter().enumerate().map(move |(g, &first)| {
                    let last = GROUPS.get(g + 1).copied().unwrap_or(TOOLS.len());
                    let group = keys.clone();
                    view()
                        .flex_row()
                        .items_center()
                        .gap(space::S1)
                        .pl(if g == 0 { space::S0 } else { space::S1 })
                        .border_l(if g == 0 { space::S0 } else { stroke::HAIRLINE })
                        .border_color(move || if floating() { color::inverse_line() } else { color::border() })
                        .children((first..last).map(move |i| group(i)))
                })),
        )
    };
    let words_text = move || typeset(text(move || props.count.get().replace("{n}", &words.get().to_string())), text::LABEL).text_color(color::muted_foreground);
    let changed = read.clone();
    let paper = view()
        .relative()
        .h(space::S9 * 3.0)
        .pl(space::S5)
        .pr(space::S3)
        .py(space::S3)
        .bg(color::card)
        .child(view().absolute().left(space::S3).top(space::S0).bottom(space::S0).w(stroke::HAIRLINE).bg(color::border).pointer_events(PointerEvents::None))
        .child(view().absolute().left(space::S3).top(space::S0).bottom(space::S0).w(stroke::BORDER).bg(color::accent).origin_top().pointer_events(PointerEvents::None).bind_transform(TransformKind::ScaleY, &margin))
        .child(
            rich_editor()
                .editor(Some(editor))
                .component_ref(&page)
                .placeholder(move || Some(props.placeholder.get()))
                .accessibility_label(move || Some(props.label.get()))
                .on_focus(move || focused.set(true))
                .on_blur(move || focused.set(false))
                .on_change(move |_: &_| {
                    let now = changed();
                    words.set(now.split_whitespace().count());
                    tick.update(|n| *n += 1);
                    cx.emit(RichTextEditorEvent::Change(now));
                })
                .on_selection_change(move |_: &_| tick.update(|n| *n += 1))
                .size_full(),
        );
    view()
        .w_full()
        .gap(space::S2)
        .child(view().flex_row().items_center().justify_between().child(caption(text(props.label).number_of_lines(1))).child(words_text()))
        .child(
            view()
                .rounded(radius::MICRO)
                .border(stroke::BORDER)
                .border_color(color::foreground)
                .focus_within(|s| s.border_color(color::ring))
                .overflow_hidden()
                .child(when(move || !floating(), {
                    let docked = bar.clone();
                    move || view().border_b(stroke::BORDER).border_color(color::foreground).bg(color::background).child(docked())
                }))
                .child(paper)
                .child(when(floating, move || view().bg(color::inverse).child(bar()))),
        )
}
