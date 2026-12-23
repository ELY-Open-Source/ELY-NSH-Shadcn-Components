//! 0036 Cascader: a path picked level by level, columns sliding in beside each other (reference image 3 DROPDOWN, image 6 rack map).

use nsh_base::TreeItem;
use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, IconVariant, icon, side},
        select::{glyph_size, popup, popup_away, turn},
        text_field::{caption, field_height},
        tree_select::{find, picker, shown},
    },
    tokens::{color, motion, size, space, stroke, text},
};

/// The props of [`Cascader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CascaderProps {
    /// The label above the box, shown upper case; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The levels: items with the items under them.
    #[prop(default)]
    pub items: Prop<Vec<TreeItem>>,
    /// The chosen path's ids, top first; the field keeps what is chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// Shown while nothing is chosen.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// What screen readers call the key back to the level above (touch screens, one column at a time).
    #[prop(default)]
    pub back: Prop<SharedString>,
    /// Shown between the levels' labels in the box.
    #[prop(default)]
    pub separator: Prop<SharedString>,
    /// The box and row height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No opening; drawn gray with a dashed border.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Cascader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CascaderEvent {
    /// A leaf was chosen: the path's ids, top first.
    Change(Vec<String>),
}

/// The items one level under the path `trail`, the top level for an empty one.
fn level(items: &[TreeItem], trail: &[SharedString]) -> Vec<TreeItem> {
    let mut row = items.to_vec();
    for id in trail {
        match row.iter().find(|i| &i.id == id) {
            Some(item) => row = item.children.clone(),
            None => return Vec::new(),
        }
    }
    row
}

/// Columns of levels: a press on a branch opens the next column, a press on a leaf chooses the path and closes; touch screens show the last column with a back key.
#[component]
pub fn Cascader(props: CascaderProps, cx: Scope<CascaderEvent>) -> impl IntoElement {
    let size = props.size;
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let open = signal(false);
    let trail = signal(Vec::<SharedString>::new());
    effect(move || {
        if open.get() {
            trail.set(chosen.get_untracked().split_last().map(|(_, up)| up.to_vec()).unwrap_or_default());
        }
    });
    let path = computed(move || {
        let names: Vec<String> = chosen.with(|path| props.items.with(|items| path.iter().filter_map(|id| find(items, id)).map(|i| i.label.to_string()).collect()));
        SharedString::from(names.join(&props.separator.get()))
    });
    let label = text::LABEL;
    let pick = move |depth: usize, item: &TreeItem| {
        let mut next = trail.get_untracked();
        next.truncate(depth);
        next.push(item.id.clone());
        if item.children.is_empty() && !item.expandable {
            chosen.set(next.clone());
            open.set(false);
            cx.emit(CascaderEvent::Change(next.iter().map(ToString::to_string).collect()));
        } else {
            trail.set(next);
        }
    };
    let column = move |depth: usize| {
        let enter = animated_value(if depth == 0 { 0.0 } else { space::S4.0 });
        animate(&enter, 0.0, motion::BASE, motion::OUT);
        let at = size.get_untracked();
        let rows = props.items.with_untracked(|items| trail.with_untracked(|t| level(items, &t[..depth.min(t.len())])));
        view()
            .w(size::PANEL_HEADER * 4.0)
            .border_l(if depth > 0 { stroke::HAIRLINE } else { space::S0 })
            .border_color(color::border)
            .role(AccessibilityRole::List)
            .bind_transform(TransformKind::TranslateX, &enter)
            .children(rows.into_iter().map(move |item| {
                let on = {
                    let id = item.id.clone();
                    move || trail.with(|t| t.get(depth) == Some(&id)) || chosen.with(|c| c.get(depth) == Some(&id))
                };
                let branch = !item.children.is_empty() || item.expandable;
                let name = item.label.clone();
                state_transition(
                    nsh_base::button()
                        .accessibility_label(Some(name.clone()))
                        .on_press(move || pick(depth, &item))
                        .flex_row()
                        .items_center()
                        .gap(space::S2)
                        .h(touch_height(field_height(at)))
                        .px(space::S3)
                        .bg({
                            let on = on.clone();
                            move || if on() { color::primary() } else { color::card() }
                        })
                        .hover({
                            let on = on.clone();
                            move |s| s.bg(move || if on() { color::primary() } else { color::muted() })
                        })
                        .focus({
                            let on = on.clone();
                            move |s| s.bg(move || if on() { color::primary() } else { color::muted() })
                        })
                        .text_color(move || if on() { color::primary_foreground() } else { color::card_foreground() }),
                )
                .child(
                    text(name)
                        .number_of_lines(1)
                        .flex_grow(1.0)
                        .font_family(label.font)
                        .font_weight(FontWeight(label.weight))
                        .text_size(label.size)
                        .uppercase(),
                )
                .child(branch.then(|| icon().glyph(IconGlyph::ArrowRight).size(Size::Small)))
            }))
    };
    let glyph = side(Size::Small);
    let back = move || {
        state_transition(
            nsh_base::button()
                .accessibility_label(move || Some(props.back.get()))
                .on_press(move || trail.update(|t| {
                    t.pop();
                }))
                .hit_slop(touch_slop(nsh_core::Size::new(glyph, glyph)))
                .flex_row()
                .items_center()
                .h(touch_height(field_height(size.get_untracked())))
                .px(space::S3)
                .border_b(stroke::HAIRLINE)
                .border_color(color::border)
                .focus(|s| s.bg(color::muted)),
        )
        .child(view().rotate(Radians(std::f32::consts::PI)).child(icon().glyph(IconGlyph::ArrowRight).variant(IconVariant::Muted).size(Size::Small)))
    };
    let columns = move || {
        dynamic(move || {
        let depth = trail.with(Vec::len);
        let deeper = props.items.with(|items| !level(items, &trail.get()).is_empty());
        let last = if deeper { depth } else { depth.saturating_sub(1) };
        if is_desktop() {
            view().flex_row().children((0..=last).map(column)).into_element()
        } else {
            view().child((last > 0).then(back)).child(column(last)).into_element()
        }
        })
    };
    let list = dynamic(move || {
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
            .trigger(
                picker(nsh_base::button(), size.get(), open, props.disabled)
                    .disabled(props.disabled)
                    .accessibility_label(move || Some(props.label.get()))
                    .focus(|s| s.border_color(color::ring))
                    .child(shown(text(move || if path.with(|s| s.is_empty()) { props.placeholder.get() } else { path.get() }).number_of_lines(1), size.get(), move || chosen.with(Vec::is_empty), props.disabled))
                    .child(turn(view(), open).child(icon().glyph(IconGlyph::ChevronDown).variant(IconVariant::Muted).size(move || glyph_size(size.get())))),
            )
            .child(columns())
    });
    view().gap(space::S1).child(caption(text(props.label).number_of_lines(1))).child(list)
}
