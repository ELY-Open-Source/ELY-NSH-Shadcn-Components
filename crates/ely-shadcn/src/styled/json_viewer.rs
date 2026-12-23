//! 0160 JsonViewer: a JSON document as a folding tree of keys and values (reference image 6 patch browser, image 3 register map).

use std::{collections::HashSet, time::Duration};

use nsh_core::prelude::*;
use serde_json::Value;

use crate::{
    CopyButtonVariant, Size,
    adaptive::touch_height,
    copy_button,
    motion::state_transition,
    styled::{icon::{IconGlyph, icon}, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`JsonViewer`]; `tree` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum JsonViewerVariant {
    /// Folding nodes with depth guides.
    #[default]
    Tree,
    /// The whole document indented as text, no folding.
    Text,
}

/// The props of [`JsonViewer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct JsonViewerProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The JSON text.
    #[prop(default)]
    pub source: Prop<SharedString>,
    /// What screen readers hear on a folded node's key, before its name.
    #[prop(default)]
    pub expand: Prop<SharedString>,
    /// What screen readers hear on an open node's key, before its name.
    #[prop(default)]
    pub collapse: Prop<SharedString>,
    /// What screen readers hear on the copy key.
    #[prop(default)]
    pub copy: Prop<SharedString>,
    /// Shown for a moment after copying.
    #[prop(default)]
    pub copied: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<JsonViewerVariant>,
}

/// A visible line of the tree.
#[derive(Debug, Clone, PartialEq)]
struct Node {
    /// Where it sits, `/`-joined keys.
    path: String,
    /// How deep it sits.
    depth: usize,
    /// Its key or index; none for the root.
    key: Option<String>,
    /// Its value as text, or its bracket and size when it has children.
    shown: String,
    /// Whether it has children.
    folds: bool,
    /// What kind of value it holds.
    kind: Kind,
}

/// The kinds of value, each with its own ink.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Text.
    Text,
    /// A number.
    Number,
    /// True, false or null.
    Word,
    /// An object or array.
    Group,
}

/// The lines of `value` with the folded paths in `shut` hidden below their node.
fn flatten(value: &Value, path: String, depth: usize, key: Option<String>, shut: &HashSet<String>, out: &mut Vec<Node>) {
    let (shown, kind, children): (String, Kind, Vec<(String, &Value)>) = match value {
        Value::Object(map) => (format!("{{}} {}", map.len()), Kind::Group, map.iter().map(|(k, v)| (k.clone(), v)).collect()),
        Value::Array(list) => (format!("[] {}", list.len()), Kind::Group, list.iter().enumerate().map(|(i, v)| (i.to_string(), v)).collect()),
        Value::String(s) => (format!("\"{s}\""), Kind::Text, Vec::new()),
        Value::Number(n) => (n.to_string(), Kind::Number, Vec::new()),
        other => (other.to_string(), Kind::Word, Vec::new()),
    };
    let folds = kind == Kind::Group && !children.is_empty();
    let open = !shut.contains(&path);
    out.push(Node { path: path.clone(), depth, key, shown, folds, kind });
    if folds && open {
        for (k, v) in children {
            flatten(v, format!("{path}/{k}"), depth + 1, Some(k), shut, out);
        }
    }
}

/// A JSON inspector: folding a node turns its chevron, a bad document shows the parser's message in red.
#[component]
pub fn JsonViewer(props: JsonViewerProps) -> impl IntoElement {
    let shut = signal(HashSet::<String>::new());
    let shown = signal(false);
    let parsed = computed(move || {
        props.source.with(|s| serde_json::from_str::<Value>(s)).map_err(|e| {
            log::error!("JsonViewer: the source is not JSON: {e}");
            e.to_string()
        })
    });
    let text_mode = move || props.variant.get() == JsonViewerVariant::Text;
    let ink = |kind: Kind| match kind {
        Kind::Text => color::foreground(),
        Kind::Number => color::accent(),
        Kind::Word | Kind::Group => color::muted_foreground(),
    };
    let line = move |n: Node| {
        let path = n.path.clone();
        let open = {
            let path = path.clone();
            move || !shut.with(|s| s.contains(&path))
        };
        let name = n.key.clone().unwrap_or_default();
        let toggle = n.folds.then(|| {
            let (path, name, open) = (path.clone(), name.clone(), open.clone());
            let turn = {
                let open = open.clone();
                move || Radians(if open() { std::f32::consts::FRAC_PI_2 } else { 0.0 })
            };
            state_transition(nsh_base::button())
                .accessibility_label({
                    let open = open.clone();
                    move || Some(format!("{} {}", if open() { props.collapse.get() } else { props.expand.get() }, name).trim_end().to_string().into())
                })
                .on_press(move || {
                    shut.update(|s| {
                        if !s.remove(&path) {
                            s.insert(path.clone());
                        }
                    })
                })
                .size(touch_height(size::CONTROL_SMALL))
                .items_center()
                .justify_center()
                .rounded(radius::KEY)
                .hover(|s| s.bg(color::muted))
                .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
                .child(view().rotate(turn).child(icon().glyph(IconGlyph::Play).size(Size::Small)))
        });
        view()
            .flex_row()
            .items_center()
            .gap(space::S1)
            .min_h(size::CONTROL_SMALL)
            .pl(Length::from(px(space::S4.0 * n.depth as f32)))
            .children(toggle)
            .child(view().w(touch_height(size::CONTROL_SMALL)).style_when(move || n.folds, |s| s.hidden()))
            .child(typeset(text(format!("{name}:")), text::BODY).text_color(color::foreground).style_when(move || name.is_empty(), |s| s.hidden()))
            .child(typeset(text(n.shown), text::BODY).flex_1().min_w(space::S0).text_color(move || ink(n.kind)))
    };
    let body = dynamic(move || match parsed.get() {
        Err(message) => typeset(text(message), text::BODY).p(space::S3).text_color(color::destructive).into_element(),
        Ok(value) if text_mode() => {
            let pretty = serde_json::to_string_pretty(&value).unwrap_or_default();
            scroll().horizontal().child(typeset(text(pretty), text::BODY).p(space::S3).text_color(color::foreground)).into_element()
        }
        Ok(value) => {
            let mut nodes = Vec::new();
            shut.with(|s| flatten(&value, String::new(), 0, None, s, &mut nodes));
            view().p(space::S2).children(nodes.into_iter().map(line)).into_element()
        }
    });
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .overflow_hidden()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .px(space::S3)
                .py(space::S1)
                .bg(color::foreground)
                .child(typeset(text(props.label), text::MICRO).uppercase().number_of_lines(1).flex_1().text_color(color::background))
                .child(typeset(text(props.copied), text::MICRO).uppercase().px(space::S1).bg(color::accent).text_color(color::accent_foreground).style_when(move || !shown.get(), |s| s.hidden()))
                .child(
                    copy_button()
                        .value(props.source)
                        .label(props.copy)
                        .variant(CopyButtonVariant::Quiet)
                        .on_copy(move || {
                            shown.set(true);
                            set_timeout(Duration::from_millis(motion::HOLD as u64), move || shown.set(false));
                        }),
                ),
        )
        .child(body)
}
