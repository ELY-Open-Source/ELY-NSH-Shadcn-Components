//! 0149 PropertyGrid: names and values in groups, filtered as you type and edited in place, each changed value with a way back.

use nsh_core::prelude::*;

use crate::{
    IconButtonVariant, Size,
    adaptive::touch_height,
    icon_button, search_field,
    styled::{
        data_table::{TITLE, frame},
        editable_table::cell_field,
        icon::{IconGlyph, IconVariant, icon},
        look::{appear, named as given, says},
        search_field::forget,
        text::{measure, typeset},
    },
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`PropertyGrid`]; `panel` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PropertyGridVariant {
    /// A bordered panel.
    #[default]
    Panel,
    /// The rows alone, for a sidebar.
    Bare,
}

/// The props of [`PropertyGrid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PropertyGridProps {
    /// The title; screen readers name the filter by it.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The group titles.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// Each property's group, an index in `groups`.
    #[prop(default)]
    pub members: Prop<Vec<u32>>,
    /// The property names.
    #[prop(default)]
    pub properties: Prop<Vec<SharedString>>,
    /// The default values, one per property; the grid keeps edits until the app sets others.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Shown in the filter while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// What screen readers call the buttons: put a changed value back, empty the filter.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PropertyGridVariant>,
}

/// What a [`PropertyGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PropertyGridEvent {
    /// A value was edited or put back: every value now, in the order of `properties`.
    Change(Vec<String>),
}

const RESTORE: usize = 0;
const CLEAR: usize = 1;

/// The narrowest the filter gets beside the title.
const FILTER: Points = px(space::S16.0 * 3.0);

/// The most of a row its name takes.
const NAME: f32 = 0.5;

/// Grouped rows; the filter leaves the names that hold its text, whatever their case, and the groups with any.
#[component]
pub fn PropertyGrid(props: PropertyGridProps, cx: Scope<PropertyGridEvent>) -> impl IntoElement {
    let values = signal(props.values.get_untracked());
    effect(move || values.set(props.values.get()));
    let query = signal(String::new());
    forget(query, move || props.title.get());
    let word = move |i: usize| Prop::bind(move || props.labels.with(|l| l.get(i).cloned()).unwrap_or_default());
    let panel = move || props.variant.get() == PropertyGridVariant::Panel;
    let original = move |i: usize| props.values.with(|d| d.get(i).cloned().unwrap_or_default());
    let value = move |i: usize| values.with(|v| v.get(i).cloned().unwrap_or_default());
    let changed = move |i: usize| original(i) != value(i);
    let matches = move |i: usize| {
        let q = query.with(|q| q.trim().to_lowercase());
        props.properties.with(|p| p.get(i).is_some_and(|n| says(n) && n.to_lowercase().contains(&q)))
    };
    let set = move |i: usize, v: SharedString| {
        values.update(|all| {
            if all.len() <= i {
                all.resize(i + 1, SharedString::default());
            }
            all[i] = v;
        });
        cx.emit(PropertyGridEvent::Change(values.with_untracked(|all| all.iter().map(ToString::to_string).collect())));
    };
    let named = computed(move || props.properties.with(|p| p.iter().map(|n| measure(n, text::BODY)).fold(0.0, f32::max)).ceil() + stroke::BORDER.0);
    let property = move |i: usize| {
        let name = move || props.properties.with(|p| p.get(i).cloned().unwrap_or_default());
        let keep = move |v: String| {
            set(i, v.into());
            true
        };
        let restorable = move || changed(i) && says(&word(RESTORE).get());
        let back = dynamic(move || {
            restorable().then(|| {
                let button = icon_button().glyph(IconGlyph::Undo).label(word(RESTORE)).variant(IconButtonVariant::Ghost).size(Size::Small);
                appear(view()).child(button.on_press(move || set(i, original(i))))
            })
        });
        view()
            .flex_row()
            .items_center()
            .gap(space::S3)
            .min_h(touch_height(size::CONTROL_SMALL) + space::S1 * 2.0)
            .pl(space::S4)
            .pr(space::S1)
            .border_t(stroke::BORDER)
            .border_color(color::border)
            .style_when(move || !matches(i), |s| s.hidden())
            .child(typeset(text(name).number_of_lines(1), text::BODY).w(move || px(named.get())).max_w(relative(NAME)).flex_shrink(0.0).text_color(color::muted_foreground))
            .child(cell_field(move || value(i), name, keep, |i| i.select_text_on_focus(true)).flex_1())
            // On phones the button takes room from its field only once it is there.
            .child(view().w(move || if is_desktop() || restorable() { touch_height(size::CONTROL_SMALL) } else { space::S0 }).ml(-space::S2).items_center().child(back))
    };
    let members = move |g: usize| props.members.with(|m| m.iter().enumerate().filter(|(_, at)| **at as usize == g).map(|(i, _)| i).collect::<Vec<_>>());
    let shown = move |g: usize| members(g).into_iter().filter(|i| matches(*i)).count();
    let group = move |g: usize| {
        let title = move || props.groups.with(|t| t.get(g).cloned().unwrap_or_default());
        view()
            .role(AccessibilityRole::Group)
            .label(title)
            .style_when(move || shown(g) == 0, |s| s.hidden())
            .child(
                view()
                    .flex_row()
                    .justify_between()
                    .gap(space::S2)
                    .px(space::S4)
                    .pt(space::S4)
                    .pb(space::S2)
                    .border_t(stroke::BORDER)
                    .border_color(color::border)
                    .text_color(color::muted_foreground)
                    .child(given(title, move || typeset(text(title).number_of_lines(1), TITLE).role(AccessibilityRole::Header)))
                    .child(typeset(text(move || shown(g).to_string()), text::CAPTION).tabular_nums()),
            )
            .children(members(g).into_iter().map(property))
    };
    let groups = move || props.groups.with(Vec::len);
    let none = dynamic(move || {
        let empty = !query.with(String::is_empty) && (0..groups()).all(|g| shown(g) == 0);
        empty.then(|| view().h(space::S16).items_center().justify_center().border_t(stroke::BORDER).border_color(color::border).child(icon().glyph(IconGlyph::Search).variant(IconVariant::Muted)))
    });
    let filter = move || view().flex_1().basis(FILTER).child(search_field().label(props.title).placeholder(props.placeholder).clear(word(CLEAR)).value(move || SharedString::from(query.get())).size(Size::Small).on_change(move |t: &String| query.set(t.clone())));
    let header = move || view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(space::S3)
        .p(space::S4)
        .child(typeset(text(props.title).number_of_lines(1), text::TITLE).flex_1().basis(FILTER).role(AccessibilityRole::Header).text_color(color::foreground))
        .child(filter());
    frame(view())
        .w_full()
        .style_when(move || !panel(), |s| s.border(space::S0).rounded(radius::NONE).bg(|| AdaptiveColor::TRANSPARENT))
        .child(given(move || props.title.get(), header))
        .child(dynamic(move || (0..groups()).map(group).collect::<Vec<_>>()))
        .child(none)
}
