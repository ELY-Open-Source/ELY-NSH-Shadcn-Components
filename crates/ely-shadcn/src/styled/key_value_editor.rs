//! 0136 KeyValueEditor: a two-column table of keys and values, rows added and removed, a repeated key flagged (reference image 7 parameter tables, image 3 TEXTFIELD).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, IconButtonVariant, Size, button, icon_button,
    adaptive::touch_height,
    motion::animate,
    styled::{
        icon::IconGlyph,
        text::typeset,
        text_field::{caption, entry, field_box, shake},
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`KeyValueEditor`]; `table` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KeyValueEditorVariant {
    /// Ruled rows in a framed table.
    #[default]
    Table,
    /// Keys in mono on an ink column, values on the card.
    Ink,
}

/// The props of [`KeyValueEditor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KeyValueEditorProps {
    /// The title, upper case.
    pub title: Prop<SharedString>,
    /// The key column's heading.
    pub key_label: Prop<SharedString>,
    /// The value column's heading.
    pub value_label: Prop<SharedString>,
    /// The first pairs, as `KEY=VALUE`.
    #[prop(default)]
    pub pairs: Prop<Vec<SharedString>>,
    /// The add key's label.
    pub add: Prop<SharedString>,
    /// What screen readers hear on a row's remove key; `{name}` is its key.
    pub remove: Prop<SharedString>,
    /// Shown under the table while a key repeats.
    #[prop(default)]
    pub duplicate: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<KeyValueEditorVariant>,
}

/// What a [`KeyValueEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KeyValueEditorEvent {
    /// A key, a value or a row changed: the pairs as `KEY=VALUE`.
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

/// A pair editor; a row slides down into place as it is added, a repeated key turns vermilion and shakes the note.
#[component]
pub fn KeyValueEditor(props: KeyValueEditorProps, cx: Scope<KeyValueEditorEvent>) -> impl IntoElement {
    let ink = move || props.variant.get() == KeyValueEditorVariant::Ink;
    let parse = |pairs: &Vec<SharedString>| {
        pairs
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let (key, value) = p.split_once(JOIN).unwrap_or((p, ""));
                Pair { id: i as u32, key: key.to_string(), value: value.to_string() }
            })
            .collect::<Vec<_>>()
    };
    let rows = signal(props.pairs.with_untracked(parse));
    let next = signal(rows.with_untracked(Vec::len) as u32);
    effect(move || {
        let fresh = props.pairs.with(parse);
        next.set(fresh.len() as u32);
        rows.set(fresh);
    });
    let repeated = move |key: &str| !key.is_empty() && rows.with(|r| r.iter().filter(|p| p.key == key).count() > 1);
    let any_repeat = move || rows.with(|r| r.iter().any(|p| repeated(&p.key)));
    let changed = move || cx.emit(KeyValueEditorEvent::Change(rows.with(|r| r.iter().map(|p| format!("{}{JOIN}{}", p.key, p.value)).collect())));
    let offset = animated_value(0.0);
    effect(move || {
        if any_repeat() {
            shake(&offset);
        }
    });
    let set = move |id: u32, key: bool, text: String| {
        rows.update(|r| {
            if let Some(p) = r.iter_mut().find(|p| p.id == id) {
                if key { p.key = text } else { p.value = text }
            }
        });
        changed();
    };
    let row = move |pair: ReadSignal<Pair>, _: ReadSignal<usize>| {
        let id = pair.get_untracked().id;
        let bad = move || pair.with(|p| repeated(&p.key));
        let enter = animated_value(0.0);
        animate(&enter, 1.0, motion::BASE, motion::OUT);
        let key = nsh_base::input().value(move || pair.get().key).label(props.key_label).auto_capitalize(AutoCapitalize::Characters).auto_correct(false).on_change(move |t: &str| set(id, true, t.to_string()));
        let value = nsh_base::input().value(move || pair.get().value).label(move || pair.get().key).auto_correct(false).on_change(move |t: &str| set(id, false, t.to_string()));
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .py(space::S1)
            .border_t(stroke::HAIRLINE)
            .border_color(color::border)
            .bind_opacity(&enter)
            .bind_transform(TransformKind::TranslateY, &enter.interpolate(&[0.0, 1.0], &[-space::S2.0, 0.0]))
            .child(
                field_box(view(), Prop::from(Size::Small), Prop::bind(bad), Prop::from(false))
                    .flex_grow(1.0)
                    .basis(space::S0)
                    .h(touch_height(size::CONTROL_SMALL))
                    .bg(move || if ink() { color::inverse() } else { color::card() })
                    .child(entry(key, Prop::from(Size::Small), Prop::bind(bad)).text_color(move || if ink() { color::inverse_foreground() } else { color::card_foreground() })),
            )
            .child(typeset(text(JOIN.to_string()), text::LABEL).text_color(color::muted_foreground))
            .child(field_box(view(), Prop::from(Size::Small), Prop::from(false), Prop::from(false)).flex_grow(1.5).basis(space::S0).h(touch_height(size::CONTROL_SMALL)).child(entry(value, Prop::from(Size::Small), Prop::from(false))))
            .child(
                icon_button()
                    .glyph(IconGlyph::Close)
                    .label(Prop::bind(move || SharedString::from(props.remove.with(|r| r.replace("{name}", &pair.get().key)))))
                    .variant(IconButtonVariant::Quiet)
                    .size(Size::Small)
                    .on_press(move || {
                        rows.update(|r| r.retain(|p| p.id != id));
                        changed();
                    }),
            )
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.title)
        .w_full()
        .gap(space::S2)
        .child(typeset(text(props.title).number_of_lines(1), text::LABEL))
        .child(
            view()
                .role(AccessibilityRole::Table)
                .p(space::S2)
                .rounded(radius::MICRO)
                .border(stroke::HAIRLINE)
                .border_color(color::foreground)
                .bg(color::card)
                .child(
                    view()
                        .flex_row()
                        .gap(space::S2)
                        .pb(space::S1)
                        .pr(space::S8)
                        .child(caption(text(props.key_label)).flex_grow(1.0).basis(space::S0))
                        .child(caption(text(props.value_label)).flex_grow(1.5).basis(space::S0).pl(space::S4)),
                )
                .child(each(rows, |p: &Pair| p.id, row)),
        )
        .child(dynamic(move || {
            any_repeat().then(|| typeset(text(props.duplicate), text::BODY).text_color(color::destructive).bind_transform(TransformKind::TranslateX, &offset))
        }))
        .child(
            view().flex_row().child(button().label(props.add).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || {
                let id = next.get_untracked();
                next.set(id + 1);
                rows.update(|r| r.push(Pair { id, key: String::new(), value: String::new() }));
                changed();
            })),
        )
}
