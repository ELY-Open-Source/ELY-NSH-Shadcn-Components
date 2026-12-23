//! 0135 QueryBuilder: rules of field, operator and value joined by AND or OR on a rail, with the query read back under them (reference image 6 patch rails, image 7 readouts).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, IconButtonVariant, Size, button, icon_button,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        select::{popup, popup_away, turn},
        text::typeset,
        text_field::{entry, field_box},
        tree_select::picker,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The props of [`QueryBuilder`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QueryBuilderProps {
    /// The title, upper case.
    pub title: Prop<SharedString>,
    /// The fields a rule can test.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// The operators a rule can use.
    #[prop(default)]
    pub operators: Prop<Vec<SharedString>>,
    /// Shown in an empty value box.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The two joins: all rules, any rule.
    #[prop(default)]
    pub combinators: Prop<Vec<SharedString>>,
    /// The add key's label.
    pub add: Prop<SharedString>,
    /// What screen readers hear on a rule's remove key; `{n}` is its number.
    pub remove: Prop<SharedString>,
    /// The label over the query readout.
    pub preview: Prop<SharedString>,
}

/// What a [`QueryBuilder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QueryBuilderEvent {
    /// A rule or the join changed: the query as read back.
    Change(String),
}

/// One rule: indexes into the fields and operators, and the typed value.
#[derive(Debug, Clone, PartialEq)]
struct Rule {
    id: u32,
    field: u32,
    op: u32,
    value: String,
}

/// Which drop-down of a rule.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Field,
    Op,
}

/// A query builder; a new rule slides in from the rail, the readout retypes as rules change.
#[component]
pub fn QueryBuilder(props: QueryBuilderProps, cx: Scope<QueryBuilderEvent>) -> impl IntoElement {
    let rules = signal(vec![Rule { id: 0, field: 0, op: 0, value: String::new() }]);
    let (next, any) = (signal(1_u32), signal(false));
    let word = move |list: Prop<Vec<SharedString>>, i: u32| list.with(|l| l.get(i as usize).cloned().unwrap_or_default());
    let join = move || word(props.combinators, u32::from(any.get()));
    let query = move || {
        rules.with(|r| {
            r.iter()
                .map(|rule| format!("{} {} {}", word(props.fields, rule.field), word(props.operators, rule.op), rule.value).trim_end().to_string())
                .collect::<Vec<_>>()
                .join(&format!(" {} ", join()))
        })
    };
    let changed = move || cx.emit(QueryBuilderEvent::Change(query()));
    let edit = move |id: u32, f: &dyn Fn(&mut Rule)| {
        rules.update(|r| r.iter_mut().filter(|rule| rule.id == id).for_each(f));
        changed();
    };
    let current = move |id: u32, part: Part| rules.with(|r| r.iter().find(|rule| rule.id == id).map(|rule| if part == Part::Field { rule.field } else { rule.op }).unwrap_or_default());
    let drop = move |id: u32, part: Part| {
        let open = signal(false);
        let list = if part == Part::Field { props.fields } else { props.operators };
        let trigger = picker(nsh_base::button(), Size::Small, open, Prop::from(false))
            .accessibility_label(move || Some(word(list, current(id, part))))
            .min_w(move || if part == Part::Field { space::S9 * 2.0 } else { space::S9 * 1.5 })
            .child(typeset(text(move || word(list, current(id, part))), text::LABEL).number_of_lines(1).flex_grow(1.0))
            .child(turn(view(), open).child(icon().glyph(IconGlyph::ChevronDown).variant(IconVariant::Muted).size(Size::Small)));
        nsh_base::popover()
            .open(move || Some(open.get()))
            .on_open_change(move |e: &nsh_base::PopoverEvent| {
                if let nsh_base::PopoverEvent::OpenChange(next, _) = e {
                    open.set(*next);
                }
            })
            .placement(Placement::Bottom)
            .align(Align::Start)
            .offset(space::S1)
            .popup_style(popup)
            .popup_starting_style(popup_away)
            .popup_ending_style(popup_away)
            .trigger(trigger)
            .child(view().role(AccessibilityRole::Listbox).py(space::S1).child(each(list, SharedString::clone, move |name: ReadSignal<SharedString>, i: ReadSignal<usize>| {
                let at = move || i.get() as u32;
                state_transition(nsh_base::button())
                    .selected(move || current(id, part) == at())
                    .accessibility_label(move || Some(name.get()))
                    .on_press(move || {
                        open.set(false);
                        edit(id, &|rule: &mut Rule| if part == Part::Field { rule.field = at() } else { rule.op = at() });
                    })
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .h(touch_height(size::CONTROL))
                    .px(space::S3)
                    .text_color(color::card_foreground)
                    .hover(|s| s.bg(color::muted))
                    .focus(|s| s.bg(color::muted))
                    .child(view().size(space::S2).bg(move || if current(id, part) == at() { color::accent() } else { AdaptiveColor::TRANSPARENT }))
                    .child(typeset(text(name), text::LABEL))
            })))
    };
    let rule_row = move |rule: ReadSignal<Rule>, index: ReadSignal<usize>| {
        let id = rule.get_untracked().id;
        let enter = animated_value(0.0);
        animate(&enter, 1.0, motion::BASE, motion::OUT);
        let value = nsh_base::input()
            .value(move || rule.get().value)
            .placeholder(move || props.placeholder.get().to_string())
            .label(move || format!("{} {}", word(props.fields, current(id, Part::Field)), word(props.operators, current(id, Part::Op))))
            .on_change(move |t: &str| {
                let typed = t.to_string();
                edit(id, &move |r: &mut Rule| r.value = typed.clone());
            });
        view()
            .flex_row()
            .items_stretch()
            .gap(space::S2)
            .bind_opacity(&enter)
            .bind_transform(TransformKind::TranslateX, &enter.interpolate(&[0.0, 1.0], &[-space::S4.0, 0.0]))
            .child(
                view()
                    .w(space::S7)
                    .items_center()
                    .child(view().w(stroke::BORDER).flex_grow(1.0).bg(move || if index.get() == 0 { AdaptiveColor::TRANSPARENT } else { color::foreground() }))
                    .child(
                        typeset(text(move || if index.get() == 0 { format!("{:02}", index.get() + 1) } else { join().to_string() }), text::MICRO)
                            .px(space::S1)
                            .bg(move || if index.get() == 0 { color::foreground() } else { color::accent() })
                            .text_color(move || if index.get() == 0 { color::background() } else { color::accent_foreground() }),
                    )
                    .child(view().w(stroke::BORDER).flex_grow(1.0).bg(color::foreground)),
            )
            .child(
                view()
                    .flex_grow(1.0)
                    .flex_shrink(1.0)
                    .min_w(space::S0)
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(space::S2)
                    .py(space::S1)
                    .child(drop(id, Part::Field))
                    .child(drop(id, Part::Op))
                    .child(field_box(view(), Prop::from(Size::Small), Prop::from(false), Prop::from(false)).flex_grow(1.0).basis(space::S9 * 2.0).h(touch_height(size::CONTROL_SMALL)).child(entry(value, Prop::from(Size::Small), Prop::from(false))))
                    .child(
                        icon_button()
                            .glyph(IconGlyph::Close)
                            .label(Prop::bind(move || SharedString::from(props.remove.with(|r| r.replace("{n}", &(index.get() + 1).to_string())))))
                            .variant(IconButtonVariant::Quiet)
                            .size(Size::Small)
                            .disabled(Prop::bind(move || rules.with(Vec::len) == 1))
                            .on_press(move || {
                                rules.update(|r| r.retain(|x| x.id != id));
                                changed();
                            }),
                    ),
            )
    };
    let join_key = move |which: bool| {
        state_transition(nsh_base::button())
            .selected(move || any.get() == which)
            .accessibility_label(move || Some(word(props.combinators, u32::from(which))))
            .on_press(move || {
                any.set(which);
                changed();
            })
            .h(touch_height(size::CONTROL_SMALL))
            .px(space::S2)
            .justify_center()
            .bg(move || if any.get() == which { color::primary() } else { AdaptiveColor::TRANSPARENT })
            .text_color(move || if any.get() == which { color::primary_foreground() } else { color::muted_foreground() })
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(typeset(text(move || word(props.combinators, u32::from(which))), text::LABEL))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.title)
        .w_full()
        .gap(space::S3)
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .pb(space::S2)
                .border_b(stroke::HAIRLINE)
                .border_color(color::foreground)
                .child(typeset(text(props.title).number_of_lines(1), text::LABEL))
                .child(view().flex_row().border(stroke::HAIRLINE).border_color(color::foreground).rounded(radius::KEY).overflow_hidden().child(join_key(false)).child(join_key(true))),
        )
        .child(view().child(each(rules, |r: &Rule| r.id, rule_row)))
        .child(
            view().flex_row().child(button().label(props.add).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || {
                let id = next.get_untracked();
                next.set(id + 1);
                rules.update(|r| r.push(Rule { id, field: 0, op: 0, value: String::new() }));
                changed();
            })),
        )
        .child(
            view()
                .gap(space::S1)
                .p(space::S3)
                .rounded(radius::MICRO)
                .bg(color::inverse)
                .child(typeset(text(props.preview), text::MICRO).uppercase().text_color(color::inverse_accent))
                .child(typeset(text(query), text::BODY).text_color(color::inverse_foreground)),
        )
}
