//! 0149 PropertyGrid: grouped name and value rows that filter as you type and edit in place (reference image 3 inspector panel, image 7 ORDERBOOKLADDER).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconButtonVariant, InlineEditVariant, SearchFieldVariant, Size, icon_button, inline_edit, search_field,
    adaptive::touch_height,
    motion::animate,
    styled::{icon::IconGlyph, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`PropertyGrid`]; `panel` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PropertyGridVariant {
    /// A framed panel with ink group bands.
    #[default]
    Panel,
    /// Open rows under hairline group titles.
    Bare,
}

/// The props of [`PropertyGrid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PropertyGridProps {
    /// The panel title, upper case.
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
    /// The filter box's placeholder.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// What screen readers hear on the key that restores a changed value.
    #[prop(default)]
    pub reset: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PropertyGridVariant>,
}

/// What a [`PropertyGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PropertyGridEvent {
    /// A value was edited or restored: every value now.
    Change(Vec<String>),
}

/// An inspector: the filter hides rows whose names miss it, an edited value gets a vermilion tick and a key back to its default.
#[component]
pub fn PropertyGrid(props: PropertyGridProps, cx: Scope<PropertyGridEvent>) -> impl IntoElement {
    let values = signal(props.values.get_untracked());
    effect(move || values.set(props.values.get()));
    let query = signal(String::new());
    let panel = move || props.variant.get() == PropertyGridVariant::Panel;
    let value = move |i: usize| values.with(|v| v.get(i).cloned().unwrap_or_default());
    let changed = move |i: usize| props.values.with(|d| d.get(i).cloned().unwrap_or_default()) != value(i);
    let matches = move |i: usize| {
        let q = query.get().to_lowercase();
        q.is_empty() || props.properties.with(|p| p.get(i).is_some_and(|n| n.to_lowercase().contains(&q)))
    };
    let set = move |i: usize, v: SharedString| {
        values.update(|all| {
            if let Some(slot) = all.get_mut(i) {
                *slot = v;
            }
        });
        cx.emit(PropertyGridEvent::Change(values.with_untracked(|all| all.iter().map(ToString::to_string).collect())));
    };
    let property = move |i: usize| {
        let name = move || props.properties.with(|p| p.get(i).cloned().unwrap_or_default());
        let tick = animated_value(if changed(i) { 1.0 } else { 0.0 });
        effect(move || animate(&tick, if changed(i) { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
        view()
            .relative()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .min_h(touch_height(size::CONTROL))
            .pl(space::S3)
            .pr(space::S1)
            .border_b(stroke::HAIRLINE)
            .border_color(color::border)
            .style_when(move || !matches(i), |s| s.hidden())
            .child(view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(space::S1).bg(color::accent).origin_top().bind_transform(TransformKind::ScaleY, &tick))
            .child(typeset(text(name), text::LABEL).uppercase().w(size::CONTROL * 4.0).number_of_lines(1).text_color(color::muted_foreground))
            .child(
                view().flex_1().min_w(space::S0).items_end().child(dynamic(move || {
                    props.values.with(|_| ());
                    inline_edit().value(move || value(i)).label(name()).variant(InlineEditVariant::Body).on_commit(move |v: &String| set(i, SharedString::from(v.clone())))
                })),
            )
            .child(
                view().w(size::TOUCH_MIN).items_center().child(dynamic(move || {
                    changed(i).then(|| {
                        icon_button()
                            .glyph(IconGlyph::Close)
                            .label(Prop::bind(move || props.reset.get()))
                            .variant(IconButtonVariant::Quiet)
                            .size(Size::Small)
                            .on_press(move || set(i, props.values.with(|d| d.get(i).cloned().unwrap_or_default())))
                    })
                })),
            )
    };
    let group = move |g: usize| {
        let members = move || props.members.with(|m| m.iter().enumerate().filter(|(_, at)| **at as usize == g).map(|(i, _)| i).collect::<Vec<_>>());
        let shown = move || members().into_iter().filter(|i| matches(*i)).count();
        view()
            .accessible(true)
            .role(AccessibilityRole::Group)
            .label(move || props.groups.with(|t| t.get(g).cloned().unwrap_or_default()))
            .style_when(move || shown() == 0, |s| s.hidden())
            .child(
                view()
                    .flex_row()
                    .justify_between()
                    .px(space::S3)
                    .py(space::S1)
                    .bg(move || if panel() { color::foreground() } else { color::background() })
                    .border_b(stroke::HAIRLINE)
                    .border_color(color::foreground)
                    .child(typeset(text(move || props.groups.with(|t| t.get(g).cloned().unwrap_or_default())), text::MICRO).uppercase().text_color(move || if panel() { color::background() } else { color::foreground() }))
                    .child(typeset(text(move || format!("{:02}", shown())), text::MICRO).text_color(move || if panel() { color::background() } else { color::muted_foreground() })),
            )
            .children(members().into_iter().map(property))
    };
    view()
        .w_full()
        .rounded(radius::MICRO)
        .border(move || if panel() { stroke::BORDER } else { space::S0 })
        .border_color(color::foreground)
        .bg(color::card)
        .overflow_hidden()
        .child(
            view()
                .gap(space::S2)
                .p(space::S3)
                .border_b(stroke::BORDER)
                .border_color(color::foreground)
                .child(typeset(text(props.title), text::TITLE).uppercase().text_color(color::foreground))
                .child(search_field().label(props.title).placeholder(props.placeholder).variant(SearchFieldVariant::Quiet).size(Size::Small).on_change(move |t: &String| query.set(t.clone()))),
        )
        .child(dynamic(move || view().children((0..props.groups.with(Vec::len)).map(group))))
}
