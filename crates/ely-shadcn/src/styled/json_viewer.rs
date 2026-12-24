//! 0160 JsonViewer: a JSON document as a tree of keys and values in the theme's code colors, its objects and lists folding.

use std::{collections::HashSet, time::Duration};

use nsh_base::{
    TextViewPart, TextViewParts, text_view,
    text_view::{Block, CodeBlock, Document},
};
use nsh_core::{TransformKind, prelude::*};
use serde_json::Value;

use crate::{
    CopyButtonVariant, Size,
    adaptive::touch_height,
    copy_button,
    motion::{spring, state_transition},
    styled::{
        data_table::{frame, ringed_inside},
        icon::{IconGlyph, IconVariant, icon, side},
        stat_card::spoken,
        look::{named, says},
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`JsonViewer`]; `tree` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum JsonViewerVariant {
    /// Rows that fold, a guide under each open object and list.
    #[default]
    Tree,
    /// The whole document as indented text.
    Text,
}

/// The props of [`JsonViewer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct JsonViewerProps {
    /// The name over the document, as a file's; screen readers call it by this.
    pub label: Prop<SharedString>,
    /// The JSON text; one that does not parse shows where it breaks.
    #[prop(default)]
    pub source: Prop<SharedString>,
    /// What screen readers hear on a folded row, before its key.
    #[prop(default)]
    pub expand: Prop<SharedString>,
    /// What screen readers hear on an open row, before its key.
    #[prop(default)]
    pub collapse: Prop<SharedString>,
    /// What screen readers call the copy button.
    #[prop(default)]
    pub copy: Prop<SharedString>,
    /// Shown for a moment after copying.
    #[prop(default)]
    pub copied: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<JsonViewerVariant>,
}

/// A visible row of the tree.
#[derive(Debug, Clone, PartialEq)]
struct Node {
    /// Where it sits, as a JSON pointer.
    path: String,
    /// How deep it sits.
    depth: usize,
    /// Its key or index; empty for the root.
    key: String,
    /// Its value as text, or its brackets around how many values it holds.
    shown: String,
    /// Whether it holds values.
    folds: bool,
    /// What kind of value it is.
    kind: Kind,
}

/// The kinds of value, each in its own color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Text.
    Text,
    /// A number, true, false or null.
    Literal,
    /// An object or a list.
    Group,
}

/// How far each level stands from the one above it.
const INDENT: Points = size::ICON_SMALL;

/// The least room for a row past its indent; a tree too deep for it scrolls sideways.
const ROOM: f32 = space::S16.0 * 3.0;

/// The most of a row's width its key takes.
const KEY: f32 = 0.5;

/// The turn of an open row's chevron, in degrees.
const OPEN: f32 = 90.0;

/// The color of a value of `kind`.
fn tone(kind: Kind) -> AdaptiveColor {
    match kind {
        Kind::Text => color::syntax_string(),
        Kind::Literal => color::syntax_number(),
        Kind::Group => color::muted_foreground(),
    }
}

/// How many values stand between `open` and `close`.
fn holding(open: char, count: usize, close: char) -> String {
    if count == 0 { format!("{open}{close}") } else { format!("{open} {count} {close}") }
}

/// The rows of `value` under `key` at `path`, those inside the paths of `shut` left out.
fn flatten(value: &Value, path: String, depth: usize, key: String, shut: &HashSet<String>, rows: &mut Vec<Node>) {
    let (shown, kind, children): (String, Kind, Vec<(String, &Value)>) = match value {
        Value::Object(map) => (holding('{', map.len(), '}'), Kind::Group, map.iter().map(|(k, v)| (k.clone(), v)).collect()),
        Value::Array(list) => (holding('[', list.len(), ']'), Kind::Group, list.iter().enumerate().map(|(i, v)| (i.to_string(), v)).collect()),
        Value::String(_) => (value.to_string(), Kind::Text, Vec::new()),
        _ => (value.to_string(), Kind::Literal, Vec::new()),
    };
    let open = !shut.contains(&path);
    rows.push(Node { path: path.clone(), depth, key, shown, folds: !children.is_empty(), kind });
    if open {
        for (key, value) in children {
            let below = format!("{path}/{}", key.replace('~', "~0").replace('/', "~1"));
            flatten(value, below, depth + 1, key, shut, rows);
        }
    }
}

/// A row that holds values folds when pressed anywhere on it, its chevron turning.
#[component]
pub fn JsonViewer(props: JsonViewerProps) -> impl IntoElement {
    let shut = signal(HashSet::<String>::new());
    let copied = signal(false);
    let clearing = stored(None::<Spawned<()>>);
    // The word is for the document copied: another one has not been.
    effect(move || {
        props.source.with(|_| ());
        copied.set(false);
    });
    let parsed = computed(move || {
        props.source.with(|s| serde_json::from_str::<Value>(s)).map_err(|e| {
            log::warn!("json viewer: the source is not JSON: {e}");
            e.to_string()
        })
    });
    let line = move |node: ReadSignal<Node>, _: ReadSignal<usize>| {
        let Node { path, depth, folds, .. } = node.get_untracked();
        let open = {
            let path = path.clone();
            computed(move || !shut.with(|s| s.contains(&path)))
        };
        let key = move || node.with(|n| n.key.clone());
        let angle = animated_value(if open.get_untracked() { OPEN } else { 0.0 });
        effect(move || spring(&angle, if open.get() { OPEN } else { 0.0 }, motion::SNAP));
        let chevron = view().w(side(Size::Small)).flex_shrink(0.0).child(dynamic(move || {
            folds.then(|| view().bind_transform(TransformKind::Rotate, &angle).child(icon().glyph(IconGlyph::ChevronRight).variant(IconVariant::Muted).size(Size::Small)))
        }));
        let code = |words: Text| typeset(words, text::CODE);
        let content = view()
            .flex_row()
            .flex_1()
            .gap(space::S1)
            .child(chevron.h(text::CODE.line_height).justify_center())
            .child(dynamic(move || (!key().is_empty()).then(|| code(text(move || format!("{}:", key()))).max_w(relative(KEY)).text_color(color::syntax_attribute))))
            .child(code(text(move || node.with(|n| n.shown.clone()))).flex_1().text_color(move || tone(node.with(|n| n.kind))));
        let guides = (0..depth).map(|level| view().absolute().top(space::S0).bottom(space::S0).left(space::S3 + INDENT * (level as f32 + 0.5)).w(stroke::BORDER).bg(color::border));
        let place = |element: View| element.relative().flex_row().items_center().pl(space::S3 + INDENT * depth as f32).pr(space::S3).py(space::S0_5).children(guides.collect::<Vec<_>>()).child(content);
        if !folds {
            return place(view()).into_element();
        }
        let button = nsh_base::button()
            .accessibility_label(move || {
                let act = if open.get() { props.collapse.get() } else { props.expand.get() };
                Some(if says(&act) { spoken([act, key().into()]) } else { spoken([key().into(), node.with(|n| n.shown.clone()).into()]) }.into())
            })
            .expanded(move || Some(open.get()))
            .on_press(move || {
                shut.update(|s| {
                    if !s.remove(&path) {
                        s.insert(path.clone());
                    }
                })
            })
            .min_h(touch_height(text::CODE.line_height + space::S0_5 * 2.0))
            .justify_center()
            .hover(|s| s.bg(color::muted))
            .focus_visible(ringed_inside)
            .child(place(view()));
        state_transition(button).into_element()
    };
    provide_context(
        TextViewParts::new()
            .part(TextViewPart::CodeBlock, |s| s.border(space::S0).rounded(radius::NONE).bg(|| AdaptiveColor::TRANSPARENT).text_size(text::CODE.size).line_height(text::CODE.line_height))
            .part(TextViewPart::CodeBlockCode, |s| s.px(space::S4).py(space::S1)),
    );
    let body = dynamic(move || match parsed.get() {
        Err(message) => view()
            .role(AccessibilityRole::Alert)
            .flex_row()
            .gap(space::S2)
            .px(space::S4)
            .py(space::S1)
            .text_color(color::destructive)
            .child(view().h(text::CODE.line_height).justify_center().child(icon().glyph(IconGlyph::Alert).size(Size::Small)))
            .child(typeset(text(message), text::CODE).flex_1())
            .into_element(),
        Ok(value) if props.variant.get() == JsonViewerVariant::Text => {
            let pretty = format!("{value:#}");
            text_view().document(move || Some(Document::new(vec![Block::CodeBlock(CodeBlock::new(Some("json".to_string()), pretty.clone()))]))).selectable(true).text_color(color::card_foreground).into_element()
        }
        Ok(value) => {
            let rows = computed(move || {
                let mut rows = Vec::new();
                shut.with(|s| flatten(&value, String::new(), 0, String::new(), s, &mut rows));
                rows
            });
            let viewport = signal(0.0_f32);
            let deepest = computed(move || rows.with(|r| r.iter().map(|n| n.depth).max().unwrap_or(0)));
            let whole = move || px(viewport.get().max(ROOM + space::S3.0 * 2.0 + INDENT.0 * deepest.get() as f32));
            let tree = view().w(whole).child(each(rows, |n: &Node| (n.path.clone(), n.folds), line));
            scroll().horizontal().on_layout(move |b: &Bounds<Points>| viewport.set(b.size.width.0)).child(tree).into_element()
        }
    });
    let copier = move || {
        copy_button().value(props.source).label(props.copy).variant(CopyButtonVariant::Ghost).size(Size::Small).on_copy(move || {
            copied.set(true);
            if let Some(clock) = clearing.replace(Some(set_timeout(Duration::from_millis(motion::HOLD as u64), move || copied.set(false)))) {
                clock.cancel();
            }
        })
    };
    let header = view()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .h(size::HEADER)
        .pl(space::S4)
        .pr(space::S2)
        .border_b(stroke::BORDER)
        .border_color(color::border)
        .child(icon().glyph(IconGlyph::File).variant(IconVariant::Muted).size(Size::Small))
        .child(typeset(text(props.label).number_of_lines(1), text::CODE).flex_1())
        .child(dynamic(move || (copied.get() && props.copied.with(|c| says(c))).then(|| typeset(text(props.copied), text::CAPTION).accessibility_live_region(|| nsh_core::LiveRegion::Polite).text_color(color::muted_foreground))))
        .child(named(move || props.copy.get(), copier));
    frame(view()).role(AccessibilityRole::Group).label(props.label).w_full().child(header).child(view().py(space::S2).child(body))
}
