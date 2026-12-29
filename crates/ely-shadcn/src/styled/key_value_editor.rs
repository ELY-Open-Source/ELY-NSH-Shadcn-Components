//! 0136 KeyValueEditor: rows of a key and its value, for environment variables, headers or metadata.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, IconButtonVariant, Size, button, icon_button,
    adaptive::touch_height,
    styled::{
        dynamic_field_list::{Arrivals, boxless, table_frame},
        icon::{IconGlyph, IconVariant, icon},
        look::says,
        text::typeset,
        text_field::{caption, entry, field_box, field_height, hint_line, shake},
    },
    tokens::{color, font, size, space, stroke, text},
};

/// The look of a [`KeyValueEditor`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KeyValueEditorVariant {
    /// A box for each key and each value.
    #[default]
    Default,
    /// The pairs in one bordered table, a rule between them.
    Table,
}

/// The props of [`KeyValueEditor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KeyValueEditorProps {
    /// The label over the rows.
    pub title: Prop<SharedString>,
    /// The heading of the keys; screen readers call each key's field by it.
    pub key_label: Prop<SharedString>,
    /// The heading of the values; screen readers call a value's field by its key.
    pub value_label: Prop<SharedString>,
    /// The pairs, each as `KEY=VALUE`; the editor keeps what is typed until the app sets others.
    #[prop(default)]
    pub pairs: Prop<Vec<SharedString>>,
    /// The label of the button that adds a row; empty shows no button.
    pub add: Prop<SharedString>,
    /// What screen readers say for a row's remove button, `{name}` its key or, while it has none, `key_label`; empty shows no button.
    pub remove: Prop<SharedString>,
    /// The error under the rows while two of them have the same key; empty shows none.
    #[prop(default)]
    pub duplicate: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<KeyValueEditorVariant>,
}

/// What a [`KeyValueEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KeyValueEditorEvent {
    /// A key or a value was typed, a row added or removed: every pair as `KEY=VALUE`.
    Change(Vec<String>),
}

/// One row.
#[derive(Debug, Clone, PartialEq)]
struct Pair {
    id: u32,
    key: String,
    value: String,
}

/// What joins a key to its value.
const JOIN: char = '=';
/// Below this width a value goes under its key.
const FOLD: f32 = space::S16.0 * 7.0;

/// The row numbered `id` that `pair` stands for.
fn parse(id: usize, pair: &str) -> Pair {
    let (key, value) = pair.split_once(JOIN).unwrap_or((pair, ""));
    Pair { id: id as u32, key: key.to_string(), value: value.to_string() }
}

/// The share of a row a value takes, half as much again as its key.
fn wider<E: Styled>(element: E) -> E {
    element.flex_grow(1.5).flex_shrink(1.0).basis(space::S0).min_w(space::S0)
}

/// Keys and values in the code face; a key used twice is marked on both rows, and a row removed hands the focus on to the add button.
#[component]
pub fn KeyValueEditor(props: KeyValueEditorProps, cx: Scope<KeyValueEditorEvent>) -> impl IntoElement {
    let table = move || props.variant.get() == KeyValueEditorVariant::Table;
    let given = |pairs: &Vec<SharedString>| pairs.iter().enumerate().map(|(i, p)| parse(i, p)).collect::<Vec<_>>();
    let rows = signal(props.pairs.with_untracked(given));
    let next = stored(rows.with_untracked(Vec::len) as u32);
    let arrivals = Arrivals::new();
    let written = |rows: &Vec<Pair>| rows.iter().map(|p| format!("{}{JOIN}{}", p.key, p.value)).collect::<Vec<_>>();
    effect(move || {
        let fresh = props.pairs.with(given);
        // An app that hands back what was reported changes nothing.
        if written(&fresh) != rows.with_untracked(written) {
            next.replace(fresh.len() as u32);
            rows.set(fresh);
        }
    });
    let repeated = move |key: &str| !key.is_empty() && rows.with(|r| r.iter().filter(|p| p.key == key).count() > 1);
    let any_repeated = computed(move || rows.with(|r| r.iter().any(|p| !p.key.is_empty() && r.iter().filter(|q| q.key == p.key).count() > 1)));
    let changed = move || cx.emit(KeyValueEditorEvent::Change(rows.with_untracked(written)));
    let offset = animated_value(0.0);
    effect(move || {
        if any_repeated.get() {
            shake(&offset);
        }
    });
    let edit = move |id: u32, set: &dyn Fn(&mut Pair)| {
        rows.update(|r| r.iter_mut().filter(|p| p.id == id).for_each(set));
        changed();
    };
    let wide = signal(0.0_f32);
    let beside = move || wide.get() >= FOLD;
    let size = Prop::from(Size::Default);
    let tall = touch_height(field_height(Size::Default));
    let removable = move || props.remove.with(|r| says(r));
    let adder = element_ref();
    let hint = move |words: Prop<SharedString>| move || if beside() { String::new() } else { words.get().to_string() };
    let row = move |pair: ReadSignal<Pair>, index: ReadSignal<usize>| {
        let id = pair.get_untracked().id;
        let bad = move || pair.with(|p| repeated(&p.key));
        let wrong = Prop::bind(bad);
        let mono = |input: nsh_base::Input| input.font_family(|| font::MONO).text_size(|| text::CODE.size);
        let key = nsh_base::input()
            .value(move || pair.get().key)
            .label(props.key_label)
            .placeholder(hint(props.key_label))
            .auto_capitalize(AutoCapitalize::Characters)
            .auto_correct(false)
            .auto_focus(arrivals.is_added(id))
            // A key holds no `=`: it would be read back as a part of the value.
            .on_change(move |t: &str| edit(id, &|p: &mut Pair| p.key = t.replace(JOIN, "")));
        let value = nsh_base::input()
            .value(move || pair.get().value)
            .label(move || Some(pair.get().key).filter(|k| says(k)).unwrap_or_else(|| props.value_label.get().to_string()))
            .placeholder(hint(props.value_label))
            .auto_capitalize(AutoCapitalize::None)
            .auto_correct(false)
            .on_change(move |t: &str| edit(id, &|p: &mut Pair| p.value = t.to_string()));
        let cell = move |input: nsh_base::Input, wrong: Prop<bool>| field_box(view(), size, wrong, Prop::from(false)).h(tall).child(mono(entry(input, size, wrong, Prop::from(false))));
        let key = boxless(cell(key, wrong), table, bad).child(when(bad, || icon().glyph(IconGlyph::Alert).variant(IconVariant::Destructive).size(Size::Small)));
        let value = boxless(cell(value, Prop::from(false)), table, || false);
        let named = move || Some(SharedString::from(pair.get().key)).filter(|k| says(k)).unwrap_or_else(|| props.key_label.get());
        let remove = move || {
            let button = icon_button()
                .glyph(IconGlyph::Close)
                .label(Prop::bind(move || SharedString::from(props.remove.with(|r| r.replace("{name}", &named())))))
                .variant(IconButtonVariant::Ghost)
                .size(Size::Small)
                .on_press(move || {
                    rows.update(|r| r.retain(|p| p.id != id));
                    changed();
                    adder.focus();
                });
            view().w(touch_height(size::CONTROL_SMALL)).h(tall).items_center().justify_center().child(button)
        };
        let fields = view()
            .flex_1()
            .min_w(space::S0)
            .gap(move || if table() { space::S0 } else { space::S2 })
            .style_when(beside, |s| s.flex_row())
            // Cells without padding, as the headings' are, split the row at the same place.
            .child(view().style_when(beside, |s| s.flex_1().min_w(space::S0)).child(key))
            .child(view().style_when(beside, wider).child(value));
        let row = view()
            .flex_row()
            .gap(space::S1)
            .py(move || if table() { space::S0 } else if beside() { space::S1 } else { space::S2 })
            .style_when(move || table() && (index.get() > 0 || beside()), |s| s.border_t(stroke::BORDER).border_color(color::border))
            .style_when(table, |s| s.pr(space::S1))
            .child(fields)
            .child(when(removable, remove));
        arrivals.place(row, index)
    };
    let heading = move |words: Prop<SharedString>| typeset(text(words).number_of_lines(1), text::BODY).style_when(table, |s| s.px(space::S3 + stroke::BORDER)).text_color(color::muted_foreground);
    // The room the remove buttons and the end of a table's row take after the fields.
    let after = move || (if removable() { touch_height(size::CONTROL_SMALL) + space::S1 } else { space::S0 }) + if table() { space::S1 } else { space::S0 };
    let headings = when(beside, move || {
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .pr(after)
            .style_when(table, |s| s.gap(space::S0).h(size::CONTROL))
            .child(view().flex_1().min_w(space::S0).child(heading(props.key_label)))
            .child(wider(view()).child(heading(props.value_label)))
    });
    let add = when(move || props.add.with(|a| says(a)), move || {
        // The row is a finger tall, so that nothing around it cuts the touches.
        view().flex_row().items_center().h(touch_height(size::CONTROL_SMALL)).child(button().label(props.add).element_ref(&adder).icon(Some(IconGlyph::Plus)).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || {
            let id = next.get();
            next.replace(id + 1);
            arrivals.add(id);
            rows.update(|r| r.push(Pair { id, key: String::new(), value: String::new() }));
            changed();
        }))
    });
    view()
        .role(AccessibilityRole::Group)
        .label(props.title)
        .w_full()
        .gap(space::S2)
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(caption(text(props.title)))
        .child(table_frame(view().role(AccessibilityRole::Table), table).child(headings).child(each(rows, |p: &Pair| p.id, row)))
        .child(when(move || any_repeated.get() && props.duplicate.with(|d| says(d)), move || hint_line(text(props.duplicate), Prop::from(true)).role(AccessibilityRole::Alert).bind_transform(TransformKind::TranslateX, &offset)))
        .child(add)
}
