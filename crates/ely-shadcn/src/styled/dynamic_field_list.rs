//! 0137 DynamicFieldList: numbered slots of one field each, added up to a limit, moved up and down and removed (reference image 2 channel slots, image 3 TEXTFIELD).

use nsh_core::prelude::*;

use crate::{
    ButtonVariant, IconButtonVariant, Size, button, icon_button,
    adaptive::touch_height,
    motion::animate,
    styled::{
        icon::IconGlyph,
        text::typeset,
        text_field::{entry, field_box},
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`DynamicFieldList`]; `slots` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DynamicFieldListVariant {
    /// Numbered slot plates in a frame.
    #[default]
    Slots,
    /// Bare rows on the page between hairlines.
    Rows,
}

/// The props of [`DynamicFieldList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DynamicFieldListProps {
    /// The title, upper case.
    pub title: Prop<SharedString>,
    /// A slot's label; `{n}` is its number.
    pub item_label: Prop<SharedString>,
    /// The first values.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The most slots.
    #[prop(default)]
    pub max: Prop<u32>,
    /// The add key's label.
    pub add: Prop<SharedString>,
    /// Shown once the list is full.
    #[prop(default)]
    pub limit: Prop<SharedString>,
    /// What screen readers hear on a slot's remove, up and down keys; `{name}` is its value.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DynamicFieldListVariant>,
}

/// What a [`DynamicFieldList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DynamicFieldListEvent {
    /// A value, a move or a slot changed: the values in order.
    Change(Vec<String>),
}

/// One slot.
#[derive(Debug, Clone, PartialEq)]
struct Item {
    id: u32,
    text: String,
}

const REMOVE: usize = 0;
const UP: usize = 1;
const DOWN: usize = 2;

/// A list of fields; a slot that moves flashes its vermilion plate, a new one drops in.
#[component]
pub fn DynamicFieldList(props: DynamicFieldListProps, cx: Scope<DynamicFieldListEvent>) -> impl IntoElement {
    let slots = move || props.variant.get() == DynamicFieldListVariant::Slots;
    let seed = |items: &Vec<SharedString>| items.iter().enumerate().map(|(i, t)| Item { id: i as u32, text: t.to_string() }).collect::<Vec<_>>();
    let list = signal(props.items.with_untracked(seed));
    let (next, moved) = (signal(list.with_untracked(Vec::len) as u32), signal(None::<u32>));
    effect(move || {
        let fresh = props.items.with(seed);
        next.set(fresh.len() as u32);
        list.set(fresh);
    });
    let full = move || list.with(Vec::len) as u32 >= props.max.get();
    let changed = move || cx.emit(DynamicFieldListEvent::Change(list.with(|l| l.iter().map(|i| i.text.clone()).collect())));
    let action = move |which: usize, name: String| props.actions.with(|a| a.get(which).map(|t| t.replace("{name}", &name)).unwrap_or_default());
    let shift = move |id: u32, by: isize| {
        list.update(|l| {
            if let Some(at) = l.iter().position(|i| i.id == id) {
                let to = at as isize + by;
                if (0..l.len() as isize).contains(&to) {
                    l.swap(at, to as usize);
                }
            }
        });
        moved.set(Some(id));
        changed();
    };
    let slot = move |item: ReadSignal<Item>, index: ReadSignal<usize>| {
        let id = item.get_untracked().id;
        let name = move || item.get().text;
        let (enter, flash) = (animated_value(0.0), animated_value(0.0));
        animate(&enter, 1.0, motion::BASE, motion::OUT);
        effect(move || {
            if moved.get() == Some(id) && !reduce_motion() {
                flash.keyframes([Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::EMPHASIS).easing(motion::OUT));
            }
        });
        let label = move || props.item_label.with(|l| l.replace("{n}", &(index.get() + 1).to_string()));
        let field = nsh_base::input().value(name).label(label).on_change(move |t: &str| {
            let typed = t.to_string();
            list.update(|l| l.iter_mut().filter(|i| i.id == id).for_each(|i| i.text = typed.clone()));
            changed();
        });
        let count = move || list.with(Vec::len);
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .py(space::S1)
            .border_t(move || if slots() { space::S0 } else { stroke::HAIRLINE })
            .border_color(color::border)
            .bind_opacity(&enter)
            .child(
                view()
                    .relative()
                    .w(space::S8)
                    .h(touch_height(size::CONTROL_SMALL))
                    .justify_center()
                    .items_center()
                    .rounded(radius::KEY)
                    .bg(move || if slots() { color::inverse() } else { AdaptiveColor::TRANSPARENT })
                    .child(view().absolute().inset(space::S0).rounded(radius::KEY).bg(color::accent).bind_opacity(&flash))
                    .child(typeset(text(move || format!("{:02}", index.get() + 1)), text::LABEL).text_color(move || if slots() { color::inverse_foreground() } else { color::muted_foreground() })),
            )
            .child(field_box(view(), Prop::from(Size::Small), Prop::from(false), Prop::from(false)).flex_grow(1.0).h(touch_height(size::CONTROL_SMALL)).child(entry(field, Prop::from(Size::Small), Prop::from(false))))
            .child(
                icon_button()
                    .glyph(IconGlyph::ChevronUp)
                    .label(Prop::bind(move || SharedString::from(action(UP, name()))))
                    .variant(IconButtonVariant::Quiet)
                    .size(Size::Small)
                    .disabled(Prop::bind(move || index.get() == 0))
                    .on_press(move || shift(id, -1)),
            )
            .child(
                icon_button()
                    .glyph(IconGlyph::ChevronDown)
                    .label(Prop::bind(move || SharedString::from(action(DOWN, name()))))
                    .variant(IconButtonVariant::Quiet)
                    .size(Size::Small)
                    .disabled(Prop::bind(move || index.get() + 1 >= count()))
                    .on_press(move || shift(id, 1)),
            )
            .child(
                icon_button()
                    .glyph(IconGlyph::Close)
                    .label(Prop::bind(move || SharedString::from(action(REMOVE, name()))))
                    .variant(IconButtonVariant::Quiet)
                    .size(Size::Small)
                    .on_press(move || {
                        list.update(|l| l.retain(|i| i.id != id));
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
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .child(typeset(text(props.title).number_of_lines(1), text::LABEL))
                .child(typeset(text(move || format!("{:02}/{:02}", list.with(Vec::len), props.max.get())), text::MICRO).text_color(move || if full() { color::accent() } else { color::muted_foreground() })),
        )
        .child(
            view()
                .role(AccessibilityRole::List)
                .gap(move || if slots() { space::S1 } else { space::S0 })
                .p(move || if slots() { space::S2 } else { space::S0 })
                .rounded(radius::MICRO)
                .border(move || if slots() { stroke::HAIRLINE } else { space::S0 })
                .border_color(color::foreground)
                .child(each(list, |i: &Item| i.id, slot)),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(space::S3)
                .child(
                    button().label(props.add).variant(ButtonVariant::Quiet).size(Size::Small).disabled(Prop::bind(full)).on_press(move || {
                        let id = next.get_untracked();
                        next.set(id + 1);
                        list.update(|l| l.push(Item { id, text: String::new() }));
                        changed();
                    }),
                )
                .child(dynamic(move || full().then(|| typeset(text(props.limit), text::BODY).text_color(color::muted_foreground)))),
        )
}
