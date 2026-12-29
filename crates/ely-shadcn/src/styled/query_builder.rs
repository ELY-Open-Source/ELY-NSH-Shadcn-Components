//! 0135 QueryBuilder: conditions of a field, an operator and a value, joined by one word on a rail, with the query read back.

use nsh_core::prelude::*;

use crate::{
    ButtonVariant, IconButtonVariant, SelectItem, SelectVariant, Size, button, icon_button, select,
    adaptive::{touch_height, touch_min},
    motion::state_transition,
    styled::{
        dynamic_field_list::Arrivals,
        icon::IconGlyph,
        look::{named, raised, ringed, says},
        text::typeset,
        text_field::{caption, entry, field_box},
    },
    tokens::{color, radius, shadow, size, space, stroke, text},
};

/// The props of [`QueryBuilder`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QueryBuilderProps {
    /// The label over the conditions.
    pub title: Prop<SharedString>,
    /// The fields a condition can test; one without a name is left out.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// The operators a condition can use; one without a name is left out.
    #[prop(default)]
    pub operators: Prop<Vec<SharedString>>,
    /// Shown while a value is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The two words that join the conditions: all must hold, any may hold; without both there is no choice between them.
    #[prop(default)]
    pub combinators: Prop<Vec<SharedString>>,
    /// The label of the button that adds a condition; empty shows no button.
    pub add: Prop<SharedString>,
    /// What screen readers say for a condition's remove button, `{n}` its place from 1; empty shows no button.
    pub remove: Prop<SharedString>,
    /// The caption over the query read back; empty shows none.
    pub preview: Prop<SharedString>,
}

/// What a [`QueryBuilder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QueryBuilderEvent {
    /// A condition or the word between them changed: the query as it is read back.
    Change(String),
}

/// One condition: indexes into the fields and the operators, and the typed value.
#[derive(Debug, Clone, PartialEq)]
struct Rule {
    id: u32,
    field: usize,
    op: usize,
    value: String,
}

/// Which list a condition chooses from.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Field,
    Op,
}

/// Below this width the operator and the value go under the field.
const FOLD: f32 = space::S16.0 * 7.0;

/// The width of the rail with the joining word.
const RAIL: Points = space::S8;

/// `index` as text, the value a select's row goes by.
fn row_value(index: usize) -> SharedString {
    index.to_string().into()
}

/// Each condition is one joined box; the last one left cannot be removed, and one removed hands the focus on to the add button.
#[component]
pub fn QueryBuilder(props: QueryBuilderProps, cx: Scope<QueryBuilderEvent>) -> impl IntoElement {
    let rules = signal(vec![Rule { id: 0, field: 0, op: 0, value: String::new() }]);
    let (next, any) = (stored(1_u32), signal(false));
    let arrivals = Arrivals::new();
    let list = move |part: Part| {
        let all = if part == Part::Field { props.fields } else { props.operators };
        all.with(|l| l.iter().filter(|name| says(name)).cloned().collect::<Vec<_>>())
    };
    // An index past the end of a list that got shorter means its last entry.
    let held = move |part: Part, index: usize| index.min(list(part).len().saturating_sub(1));
    let word = move |part: Part, index: usize| list(part).get(held(part, index)).cloned().unwrap_or_default();
    let joint = move |any: bool| props.combinators.with(|c| c.get(usize::from(any)).cloned()).unwrap_or_default();
    let several = computed(move || rules.with(Vec::len) > 1);
    let removable = move || props.remove.with(|r| says(r));
    let adder = element_ref();
    let query = move || {
        let parts = rules.with(|r| r.iter().map(|r| format!("{} {} {}", word(Part::Field, r.field), word(Part::Op, r.op), r.value).trim_end().to_string()).collect::<Vec<_>>());
        let word = joint(any.get());
        if says(&word) { parts.join(&format!(" {word} ")) } else { parts.join(" ") }
    };
    let changed = move || cx.emit(QueryBuilderEvent::Change(untracked(query)));
    let edit = move |id: u32, set: &dyn Fn(&mut Rule)| {
        rules.update(|r| r.iter_mut().filter(|r| r.id == id).for_each(set));
        changed();
    };
    let wide = signal(0.0_f32);
    let beside = move || wide.get() >= FOLD;
    let small = Prop::from(Size::Small);
    let tall = touch_height(size::CONTROL_SMALL);
    let condition = move |rule: ReadSignal<Rule>, index: ReadSignal<usize>| {
        let id = rule.get_untracked().id;
        let at = move |part: Part| rule.with(|r| held(part, if part == Part::Field { r.field } else { r.op }));
        let choice = move |part: Part| {
            when(move || !list(part).is_empty(), move || {
                select()
                    .label(Prop::bind(move || word(part, at(part))))
                    .items(Prop::bind(move || list(part).into_iter().enumerate().map(|(i, name)| SelectItem::new(row_value(i), name)).collect()))
                    .value(Prop::bind(move || Some(row_value(at(part)))))
                    .variant(SelectVariant::Ghost)
                    .size(Size::Small)
                    .on_change(move |v: &String| {
                        let Ok(i) = v.parse::<usize>() else { return };
                        edit(id, &|r: &mut Rule| if part == Part::Field { r.field = i } else { r.op = i });
                    })
                    .flex_1()
                    .min_w(space::S0)
            })
        };
        // What screen readers call the value: the field and the operator it goes with.
        let tested = move || {
            let words = format!("{} {}", word(Part::Field, at(Part::Field)), word(Part::Op, at(Part::Op))).trim().to_string();
            if says(&words) { words } else { props.title.get().to_string() }
        };
        let value = nsh_base::input()
            .value(move || rule.get().value)
            .placeholder(move || props.placeholder.get().to_string())
            .label(tested)
            .auto_capitalize(AutoCapitalize::None)
            .auto_correct(false)
            .on_change(move |t: &str| edit(id, &|r: &mut Rule| r.value = t.to_string()));
        let value = field_box(view(), small, Prop::from(false), Prop::from(false))
            .border_color(|| AdaptiveColor::TRANSPARENT)
            .bg(|| AdaptiveColor::TRANSPARENT)
            .shadow_none()
            .flex_1()
            .min_w(space::S0)
            .h(tall)
            .child(entry(value, small, Prop::from(false), Prop::from(false)));
        let remove = move || {
            view().w(tall).h(tall).items_center().justify_center().child(
                icon_button()
                    .glyph(IconGlyph::Close)
                    .label(Prop::bind(move || SharedString::from(props.remove.with(|r| r.replace("{n}", &(index.get() + 1).to_string())))))
                    .variant(IconButtonVariant::Ghost)
                    .size(Size::Small)
                    .disabled(Prop::bind(move || !several.get()))
                    .on_press(move || {
                        rules.update(|r| r.retain(|r| r.id != id));
                        changed();
                        adder.focus();
                    }),
            )
        };
        let rule_line = || view().w(stroke::BORDER).self_stretch().bg(color::input);
        let first = view().flex_row().style_when(beside, |s| s.w(space::S16 * 2.5)).child(choice(Part::Field)).child(when(move || !beside() && removable(), remove));
        let second = view()
            .flex_row()
            .style_when(beside, |s| s.flex_1().min_w(space::S0))
            .child(view().flex_row().w(space::S16 * 2.0).child(choice(Part::Op)))
            .child(rule_line())
            .child(value);
        let joined = view()
            .flex_1()
            .min_w(space::S0)
            .rounded(radius::MD)
            .border(stroke::BORDER)
            .border_color(color::input)
            .bg(raised)
            .shadow(shadow::XS)
            .style_when(beside, |s| s.flex_row())
            .child(first)
            .child(view().bg(color::input).style_when(beside, |s| s.w(stroke::BORDER).self_stretch()).style_when(move || !beside(), |s| s.h(stroke::BORDER)))
            .child(second)
            .child(when(move || beside() && removable(), remove));
        // The rail runs from the first condition to the last, the joining word on it before each but the first; one condition needs none.
        let stretch = move |shown: bool| view().w(stroke::BORDER).flex_1().bg(if shown { color::border } else { || AdaptiveColor::TRANSPARENT });
        let rail = view()
            .w(RAIL)
            .items_center()
            .style_when(move || !several.get(), |s| s.hidden())
            .child(dynamic(move || stretch(index.get() > 0)))
            .child(dynamic(move || {
                if index.get() > 0 && says(&joint(any.get())) {
                    typeset(text(move || joint(any.get())).number_of_lines(1), text::CAPTION).max_w(relative(1.0)).py(space::S0_5).text_color(color::muted_foreground).into_element()
                } else {
                    view().size(space::S1_5).rounded(radius::FULL).bg(color::input).into_element()
                }
            }))
            .child(dynamic(move || stretch(index.get() + 1 < rules.with(Vec::len))));
        arrivals.place(view().flex_row().gap(space::S2).child(rail).child(view().flex_1().min_w(space::S0).py(space::S1).child(joined)), index)
    };
    let joining = move |which: bool| {
        let on = move || any.get() == which;
        let radio = nsh_base::radio()
            .checked(on)
            .accessibility_label(move || Some(joint(which)))
            .on_change(move |_: &bool| {
                any.set(which);
                changed();
            })
            .h(touch_height(size::CONTROL_SMALL - (space::S1 + stroke::BORDER) * 2.0))
            .min_w(touch_min())
            .flex_shrink(1.0)
            .items_center()
            .justify_center()
            .px(space::S2_5)
            .rounded(radius::MD)
            .border(stroke::BORDER)
            .border_color(AdaptiveColor::TRANSPARENT)
            .text_color(move || if on() { color::foreground() } else { color::muted_foreground() })
            .style_when(on, |s| s.bg(raised).shadow(shadow::SM))
            .hover(|s| s.text_color(color::foreground))
            .focus_visible(ringed)
            .child(typeset(text(move || joint(which)).number_of_lines(1), text::LABEL));
        state_transition(radio)
    };
    let join = when(move || says(&joint(false)) && says(&joint(true)), move || {
        nsh_base::radio_group()
            .accessibility_label(move || Some(props.title.get()))
            .flex_shrink(1.0)
            .flex_row()
            .p(space::S1)
            .rounded(radius::LG)
            .bg(color::muted)
            .child(joining(false))
            .child(joining(true))
    });
    let add = when(move || props.add.with(|a| says(a)), move || {
        button().label(props.add).element_ref(&adder).flex_shrink(1.0).icon(Some(IconGlyph::Plus)).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || {
            let id = next.get();
            next.replace(id + 1);
            rules.update(|r| r.push(Rule { id, field: 0, op: 0, value: String::new() }));
            changed();
        })
    });
    view()
        .role(AccessibilityRole::Group)
        .label(props.title)
        .w_full()
        .gap(space::S3)
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(view().flex_row().items_center().justify_between().gap(space::S4).child(caption(text(props.title)).flex_shrink(1.0)).child(join))
        .child(view().child(each(rules, |r: &Rule| r.id, condition)))
        .child(view().flex_row().pl(move || if several.get() { RAIL + space::S2 } else { space::S0 }).child(add))
        .child(
            view()
                .gap(space::S1)
                .p(space::S3)
                .rounded(radius::LG)
                .bg(color::muted)
                .child(named(move || props.preview.get(), move || typeset(text(props.preview), text::CAPTION).text_color(color::muted_foreground)))
                .child(typeset(text(query), text::CODE).text_color(color::foreground)),
        )
}
