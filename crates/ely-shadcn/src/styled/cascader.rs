//! 0036 Cascader: a path picked level by level, a column for each beside the last, dropped below a box like a select's.

use nsh_base::TreeItem;
use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        look::{dimmed, ringed, row},
        text::typeset,
        tree_select::{Dropper, ROWS, branch, row_height, worded},
    },
    tokens::{color, motion, space, stroke, text},
};

/// The props of [`Cascader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CascaderProps {
    /// The label above the box; screen readers name the box by it.
    pub label: Prop<SharedString>,
    /// The levels: items with the items under them.
    #[prop(default)]
    pub items: Prop<Vec<TreeItem>>,
    /// The chosen path's ids, top first; the box keeps what is chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// Shown while nothing is chosen.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// What screen readers call the button back to the level above, on touch screens, which show one level at a time; empty, by the level above.
    #[prop(default)]
    pub back: Prop<SharedString>,
    /// Shown between the levels' labels in the box.
    #[prop(default)]
    pub separator: Prop<SharedString>,
    /// The box height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No opening.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Cascader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CascaderEvent {
    /// A leaf was chosen: the path's ids, top first.
    Change(Vec<String>),
}

/// The width of a column beside others.
const COLUMN: Points = Points(space::S16.0 * 3.0);

/// The items one level under the path `trail`, the top level for an empty one.
fn level(items: &[TreeItem], trail: &[SharedString]) -> Vec<TreeItem> {
    let mut row = items.to_vec();
    for id in trail {
        match row.iter().find(|i| i.id == *id) {
            Some(item) => row = item.children.clone(),
            None => return Vec::new(),
        }
    }
    row
}

/// The labels along `path`, none when an id of it is not there.
fn labels(items: &[TreeItem], path: &[SharedString]) -> Option<Vec<SharedString>> {
    let mut row = items;
    path.iter()
        .map(|id| {
            let item = row.iter().find(|i| i.id == *id)?;
            row = &item.children;
            Some(item.label.clone())
        })
        .collect()
}

/// A press on a branch opens the next column, a press on a leaf chooses the path and closes the popup; touch screens show the last column under a way back.
#[component]
pub fn Cascader(props: CascaderProps, cx: Scope<CascaderEvent>) -> impl IntoElement {
    let (size, open) = (props.size, signal(false));
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let items = computed(move || props.items.with(|items| worded(items)));
    let trail = signal(Vec::<SharedString>::new());
    // A level whose way there is gone closes.
    effect(move || {
        let there = trail.with(|t| items.with(|items| (0..=t.len()).rev().find(|n| labels(items, &t[..*n]).is_some()))).unwrap_or_default();
        if there < trail.with_untracked(Vec::len) {
            trail.update(|t| t.truncate(there));
        }
    });
    // The side the next column comes from: the right going down, the left going back.
    let from = signal(1.0_f32);
    effect(move || {
        if open.get() {
            trail.set(chosen.get_untracked().split_last().map(|(_, up)| up.to_vec()).unwrap_or_default());
        }
    });
    let path = move || {
        let names = chosen.with(|path| items.with(|items| labels(items, path)))?;
        (!names.is_empty()).then(|| SharedString::from(names.join(&props.separator.get())))
    };
    let pick = move |depth: usize, item: &TreeItem| {
        let mut next = trail.get_untracked();
        next.truncate(depth);
        next.push(item.id.clone());
        if branch(item) {
            from.set(1.0);
            trail.set(next);
            return;
        }
        open.set(false);
        if chosen.get_untracked() != next {
            chosen.set(next.clone());
            cx.emit(CascaderEvent::Change(next.iter().map(ToString::to_string).collect()));
        }
    };
    let option = move |above: &[SharedString], item: TreeItem| {
        let depth = above.len();
        let at = size.get_untracked();
        let name = item.label.clone();
        let (id, deeper) = (item.id.clone(), branch(&item));
        let here = {
            let id = id.clone();
            computed(move || trail.with(|t| t.get(depth) == Some(&id)))
        };
        let whole = [above, &[id]].concat();
        let on = computed(move || !deeper && chosen.with(|c| *c == whole));
        let end = dynamic(move || if deeper { Some(icon().glyph(IconGlyph::ChevronRight).variant(IconVariant::Muted).size(Size::Small)) } else { on.get().then(|| icon().glyph(IconGlyph::Check).size(Size::Small)) });
        let button = nsh_base::button()
            .accessibility_label(Some(name.clone()))
            .disabled(item.disabled)
            .selected(on)
            .expanded(move || deeper.then(|| here.get()))
            .on_press(move || pick(depth, &item))
            .style_with(move |s| row(s, at))
            .border(stroke::BORDER)
            .border_color(AdaptiveColor::TRANSPARENT)
            .bg(move || if here.get() { color::accent() } else { AdaptiveColor::TRANSPARENT })
            .hover(|s| s.bg(color::accent))
            .focus_visible(ringed)
            .disabled_style(dimmed)
            .child(typeset(text(name).number_of_lines(1), text::BODY).flex_1().style_when(here, |s| s.font_weight(FontWeight(text::LABEL.weight))))
            .child(end);
        state_transition(button)
    };
    let back = move |above: &[SharedString]| {
        let at = size.get_untracked();
        let (above, up) = (above.to_vec(), above.len() - 1);
        let name = move || items.with(|items| labels(items, &above)).and_then(|names| names.last().cloned()).unwrap_or_default();
        let button = nsh_base::button()
            .accessibility_label(move || Some(props.back.get()).filter(|b| !b.trim().is_empty()))
            .on_press(move || {
                from.set(-1.0);
                // Not one level less: the trail also holds an open branch that has nothing to show.
                trail.update(|t| t.truncate(up));
            })
            .style_with(move |s| row(s, at))
            .text_color(color::muted_foreground)
            .focus_visible(ringed)
            .child(icon().glyph(IconGlyph::ChevronLeft).size(Size::Small))
            .child(typeset(text(name).number_of_lines(1), text::LABEL).flex_1());
        state_transition(button)
    };
    let content = move |width: Signal<Points>| {
        let single = !is_desktop();
        let columns = computed(move || {
            let path = trail.get();
            let deeper = items.with(|items| !level(items, &path).is_empty());
            let last = if deeper { path.len() } else { path.len().saturating_sub(1) };
            ((if single { last } else { 0 })..=last).map(|depth| path[..depth].to_vec()).collect::<Vec<_>>()
        });
        let column = move |above: ReadSignal<Vec<SharedString>>, _: ReadSignal<usize>| {
            let above = above.get_untracked();
            let depth = above.len();
            let enter = animated_value(if depth == 0 && from.get_untracked() > 0.0 { 1.0 } else { 0.0 });
            animate(&enter, 1.0, motion::BASE, motion::OUT);
            let back = (single && depth > 0).then(|| back(&above));
            let rows = dynamic(move || items.with(|items| level(items, &above)).into_iter().map(|item| option(&above, item)).collect::<Vec<_>>());
            view()
                .w(move || if single { width.get() - stroke::BORDER * 2.0 } else { COLUMN })
                .p(space::S1)
                .when(depth > 0 && !single, |v| v.border_l(stroke::BORDER).border_color(color::border))
                .role(AccessibilityRole::List)
                .bind_opacity(&enter)
                .bind_transform(TransformKind::TranslateX, &enter.interpolate(&[0.0, 1.0], &[from.get_untracked() * space::S2.0, 0.0]))
                .child(back)
                .child(scroll().max_h(touch_height(row_height(size.get_untracked())) * ROWS).child(rows))
        };
        view().flex_row().items_stretch().child(each(columns, |above: &Vec<SharedString>| above.clone(), column)).into_element()
    };
    Dropper { label: props.label, placeholder: props.placeholder, size, open, disabled: props.disabled }.present(path, content)
}
