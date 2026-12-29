//! 0137 DynamicFieldList: a list of fields to add to, reorder and remove from, up to a limit.

use nsh_core::{TransformKind, element::Stored, prelude::*};

use crate::{
    ButtonVariant, IconButtonVariant, Size, button, icon_button,
    adaptive::{touch_height, touch_slop},
    motion::{animate, spring},
    styled::{
        icon::IconGlyph,
        look::says,
        text::typeset,
        text_field::{caption, entry, field_box, field_height},
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`DynamicFieldList`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DynamicFieldListVariant {
    /// A box for each value.
    #[default]
    Default,
    /// The values in one bordered table, a rule between them.
    Table,
}

/// The props of [`DynamicFieldList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DynamicFieldListProps {
    /// The label over the list; a count stands across from it while there is a limit.
    pub title: Prop<SharedString>,
    /// What screen readers call a field; `{n}` is its place from 1.
    pub item_label: Prop<SharedString>,
    /// The values; the list keeps what is typed, moved and removed until the app sets others.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The most values: the add button stops there. `0` sets no limit.
    #[prop(default)]
    pub max: Prop<u32>,
    /// The label of the button that adds a field; empty shows no button.
    pub add: Prop<SharedString>,
    /// The line beside that button once the list is full.
    #[prop(default)]
    pub limit: Prop<SharedString>,
    /// What screen readers say for a field's remove, up and down buttons, `{name}` its value or, while it has none, its label; a button without a text is left out.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DynamicFieldListVariant>,
}

/// What a [`DynamicFieldList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DynamicFieldListEvent {
    /// A value was typed, moved, added or removed: all of them, in order.
    Change(Vec<String>),
}

/// One field.
#[derive(Debug, Clone, PartialEq)]
struct Item {
    id: u32,
    text: String,
}

const REMOVE: usize = 0;
const UP: usize = 1;
const DOWN: usize = 2;

/// What a list knows of its rows: whether the first ones are drawn, and the row a press just added.
#[derive(Clone, Copy)]
pub(crate) struct Arrivals {
    drawn: Stored<bool>,
    added: Stored<Option<u32>>,
}

impl Arrivals {
    /// For a list being made.
    pub(crate) fn new() -> Self {
        let drawn = stored(false);
        request_animation_frame(move |_| {
            drawn.replace(true);
        });
        Self { drawn, added: stored(None) }
    }

    /// Row `id` is about to be added by a press.
    pub(crate) fn add(&self, id: u32) {
        self.added.replace(Some(id));
    }

    /// Whether row `id` was just added by a press, so that its field takes the focus: true once, as a later row may get the same number.
    pub(crate) fn is_added(&self, id: u32) -> bool {
        let added = self.added.get() == Some(id);
        if added {
            self.added.replace(None);
        }
        added
    }

    /// `row`, the one at `index`: it fades in when it comes after the first ones, and springs to its new place when rows move or go.
    pub(crate) fn place(&self, row: View, index: ReadSignal<usize>) -> View {
        let late = self.drawn.get();
        let (shown, slide) = (animated_value(if late { 0.0 } else { 1.0 }), animated_value(0.0));
        if late {
            animate(&shown, 1.0, motion::BASE, motion::OUT);
        }
        let (place, tall) = (stored(index.get_untracked()), stored(0.0_f32));
        effect(move || {
            let now = index.get();
            let before = place.replace(now);
            if now != before && !reduce_motion() {
                slide.set((before as f32 - now as f32) * tall.get());
                spring(&slide, 0.0, motion::GENTLE);
            }
        });
        row.on_layout(move |frame: &Bounds<Points>| {
            tall.replace(frame.size.height.0);
        })
        .bind_opacity(&shown)
        .bind_transform(TransformKind::TranslateY, &slide)
    }
}

/// A field that loses its box inside a table until it edits, or while `wrong`.
pub(crate) fn boxless(field: View, table: impl Fn() -> bool + 'static, wrong: impl Fn() -> bool + 'static) -> View {
    field.style_when(move || table() && !wrong(), |s| s.border_color(AdaptiveColor::TRANSPARENT).bg(AdaptiveColor::TRANSPARENT).shadow_none())
}

/// The frame of a table of fields, or none while not a `table`.
pub(crate) fn table_frame(rows: View, table: impl Fn() -> bool + 'static) -> View {
    rows.style_when(table, |s| s.rounded(radius::LG).border(stroke::BORDER).border_color(color::border).bg(color::card))
}

/// Buttons after each field move it one place or remove it; a field just added takes the focus, one removed hands it on to the add button.
#[component]
pub fn DynamicFieldList(props: DynamicFieldListProps, cx: Scope<DynamicFieldListEvent>) -> impl IntoElement {
    let table = move || props.variant.get() == DynamicFieldListVariant::Table;
    let seed = |items: &Vec<SharedString>| items.iter().enumerate().map(|(i, t)| Item { id: i as u32, text: t.to_string() }).collect::<Vec<_>>();
    let list = signal(props.items.with_untracked(seed));
    let next = stored(list.with_untracked(Vec::len) as u32);
    let arrivals = Arrivals::new();
    let values = move || list.with(|l| l.iter().map(|i| i.text.clone()).collect::<Vec<_>>());
    effect(move || {
        let fresh = props.items.with(seed);
        // An app that hands back what was reported changes nothing.
        if fresh.iter().map(|i| &i.text).ne(untracked(values).iter()) {
            next.replace(fresh.len() as u32);
            list.set(fresh);
        }
    });
    let count = move || list.with(Vec::len);
    let full = move || props.max.get() > 0 && count() as u32 >= props.max.get();
    let changed = move || cx.emit(DynamicFieldListEvent::Change(untracked(values)));
    let shift = move |id: u32, by: isize| {
        list.update(|l| {
            if let Some(at) = l.iter().position(|i| i.id == id) {
                let to = at.saturating_add_signed(by).min(l.len() - 1);
                l.swap(at, to);
            }
        });
        changed();
    };
    let size = Prop::from(Size::Default);
    let acts = move |which: usize| props.actions.with(|a| a.get(which).is_some_and(|t| says(t)));
    let any = move || [UP, DOWN, REMOVE].into_iter().any(acts);
    // What the last button of a row reaches past itself on touch screens.
    let past = touch_slop(nsh_core::Size::new(size::CONTROL_SMALL, size::CONTROL_SMALL)).right;
    let after = move || if any() { past } else { space::S0 };
    let adder = element_ref();
    let row = move |item: ReadSignal<Item>, index: ReadSignal<usize>| {
        let id = item.get_untracked().id;
        let place = move || props.item_label.with(|l| l.replace("{n}", &(index.get() + 1).to_string()));
        let named = move || Some(item.get().text).filter(|t| says(t)).unwrap_or_else(place);
        let action = move |which: usize| Prop::bind(move || SharedString::from(props.actions.with(|a| a.get(which).map(|t| t.replace("{name}", &named())).unwrap_or_default())));
        let field = nsh_base::input()
            .value(move || item.get().text)
            .label(place)
            .auto_capitalize(AutoCapitalize::None)
            .auto_correct(false)
            .auto_focus(arrivals.is_added(id))
            .on_change(move |t: &str| {
                list.update(|l| l.iter_mut().filter(|i| i.id == id).for_each(|i| i.text = t.to_string()));
                changed();
            });
        let field = field_box(view(), size, Prop::from(false), Prop::from(false)).h(touch_height(field_height(Size::Default))).child(entry(field, size, Prop::from(false), Prop::from(false)));
        let press = move |glyph: IconGlyph, which: usize| icon_button().glyph(glyph).label(action(which)).variant(IconButtonVariant::Ghost).size(Size::Small);
        let (up, down) = (element_ref(), element_ref());
        // At an end the button pressed takes no more presses: the focus goes on to the one that leads back.
        let lift = move || {
            shift(id, -1);
            if list.with_untracked(|l| l.first().is_some_and(|i| i.id == id)) {
                down.focus();
            }
        };
        let lower = move || {
            shift(id, 1);
            if list.with_untracked(|l| l.last().is_some_and(|i| i.id == id)) {
                up.focus();
            }
        };
        // On touch screens the buttons stand 12 pt apart, so that their targets meet without crossing.
        let buttons = move || {
            view()
                .flex_row()
                .items_center()
                .gap(if is_desktop() { space::S0_5 } else { space::S3 })
                .child(when(move || acts(UP), move || press(IconGlyph::ChevronUp, UP).element_ref(&up).disabled(Prop::bind(move || index.get() == 0)).on_press(lift)))
                .child(when(move || acts(DOWN), move || press(IconGlyph::ChevronDown, DOWN).element_ref(&down).disabled(Prop::bind(move || index.get() + 1 >= count())).on_press(lower)))
                .child(when(move || acts(REMOVE), move || {
                    press(IconGlyph::Close, REMOVE).on_press(move || {
                        list.update(|l| l.retain(|i| i.id != id));
                        changed();
                        adder.focus();
                    })
                }))
        };
        let row = view()
            .flex_row()
            .items_center()
            .gap(if is_desktop() { space::S1 } else { space::S3 })
            .py(move || if table() { space::S0 } else { space::S1 })
            .style_when(move || table() && index.get() > 0, |s| s.border_t(stroke::BORDER).border_color(color::border))
            .pr(move || if table() { space::S1.max(after()) } else { after() })
            .child(boxless(field, table, || false).flex_1().min_w(space::S0))
            .child(when(any, buttons));
        arrivals.place(row, index)
    };
    let tally = when(move || props.max.get() > 0, move || {
        typeset(text(move || format!("{}/{}", count(), props.max.get())), text::BODY).tabular_nums().text_color(color::muted_foreground)
    });
    let add = when(move || props.add.with(|a| says(a)), move || {
        button().label(props.add).element_ref(&adder).icon(Some(IconGlyph::Plus)).variant(ButtonVariant::Outline).size(Size::Small).disabled(Prop::bind(full)).on_press(move || {
            let id = next.get();
            next.replace(id + 1);
            arrivals.add(id);
            list.update(|l| l.push(Item { id, text: String::new() }));
            changed();
        })
    });
    view()
        .role(AccessibilityRole::Group)
        .label(props.title)
        .w_full()
        .gap(space::S2)
        .child(view().flex_row().justify_between().gap(space::S4).child(caption(text(props.title)).flex_shrink(1.0)).child(tally))
        .child(table_frame(view().role(AccessibilityRole::List), table).child(each(list, |i: &Item| i.id, row)))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(space::S3)
                .child(add)
                .child(when(move || full() && props.limit.with(|l| says(l)), move || typeset(text(props.limit), text::BODY).flex_shrink(1.0).text_color(color::muted_foreground))),
        )
}
