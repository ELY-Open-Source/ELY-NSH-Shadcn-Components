//! 0170 DropdownMenu: one setting chosen from a dropped list, the choice checked and named on the key (reference image 3 DROPDOWN, image 4 source selector).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{icon::{IconGlyph, icon}, select::{popup, popup_away}, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`DropdownMenu`]; `field` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DropdownMenuVariant {
    /// A framed key with its name above the choice.
    #[default]
    Field,
    /// The choice alone with its chevron, no frame.
    Quiet,
}

/// The props of [`DropdownMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuProps {
    /// What screen readers call the list.
    pub label: Prop<SharedString>,
    /// The key's name.
    #[prop(default)]
    pub trigger: Prop<SharedString>,
    /// The choices.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The choice made.
    #[prop(default)]
    pub value: Prop<u32>,
    /// What screen readers hear on the checked row; `{item}` is its name.
    #[prop(default)]
    pub checked: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DropdownMenuVariant>,
    /// The key's height: 32, 40 or 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`DropdownMenu`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuEvent {
    /// Another choice was made: its index.
    #[args(index)]
    Change(u32),
}

/// The key's height for `size`.
fn height(size: Size) -> Points {
    match size {
        Size::Small => size::CONTROL,
        Size::Default => size::CONTROL_LARGE,
        Size::Large => size::CONTROL_LARGE + space::S2,
    }
}

/// A dropdown: the check draws in on the new choice while its name rolls up on the key.
#[component]
pub fn DropdownMenu(props: DropdownMenuProps, cx: Scope<DropdownMenuEvent>) -> impl IntoElement {
    let quiet = move || props.variant.get() == DropdownMenuVariant::Quiet;
    let value = signal(props.value.get_untracked() as usize);
    effect(move || value.set(props.value.get() as usize));
    let open = signal(false);
    let turn = animated_value(0.0);
    effect(move || animate(&turn, if open.get() { std::f32::consts::PI } else { 0.0 }, motion::BASE, motion::OUT));
    let name = move |i: usize| props.items.with(|t| t.get(i).cloned().unwrap_or_default());
    let row = move |i: usize| {
        let on = move || value.get() == i;
        let tick = animated_value(if on() { 1.0 } else { 0.0 });
        effect(move || animate(&tick, if on() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
        state_transition(nsh_base::menu_item())
            .accessibility_label(move || Some(if on() { SharedString::from(props.checked.with(|c| c.replace("{item}", &name(i)))) } else { name(i) }))
            .on_select(move || {
                value.set(i);
                cx.emit(DropdownMenuEvent::Change(i as u32));
            })
            .flex_row()
            .items_center()
            .gap(space::S3)
            .min_h(touch_height(size::CONTROL))
            .px(space::S3)
            .hover(|s| s.bg(color::muted))
            .focus(|s| s.bg(color::muted))
            .child(view().size(space::S4).items_center().justify_center().border(stroke::HAIRLINE).border_color(move || if on() { color::accent() } else { color::border() }).child(view().bind_transform(TransformKind::Scale, &tick).text_color(color::accent).child(icon().glyph(IconGlyph::Check).size(Size::Small))))
            .child(typeset(text(move || name(i)), text::LABEL).uppercase().text_color(move || if on() { color::foreground() } else { color::muted_foreground() }))
    };
    let key = state_transition(nsh_base::button())
        .accessibility_label(move || Some(SharedString::from(format!("{} {}", props.trigger.get(), name(value.get())))))
        .flex_row()
        .items_center()
        .gap(space::S3)
        .self_start()
        .min_h(move || touch_height(height(props.size.get())))
        .px(space::S3)
        .rounded(radius::KEY)
        .border(move || if quiet() { space::S0 } else { stroke::BORDER })
        .border_color(color::foreground)
        .bg(move || if quiet() { AdaptiveColor::TRANSPARENT } else { color::card() })
        .hover(|s| s.bg(color::muted))
        .focus_visible(|s| s.bg(color::muted))
        .child(
            view()
                .child(typeset(text(props.trigger), text::MICRO).uppercase().text_color(color::muted_foreground).style_when(quiet, |s| s.hidden()))
                .child(dynamic(move || {
                    let at = value.get();
                    let rise = animated_value(0.0);
                    if !reduce_motion() {
                        rise.keyframes([Keyframe::new(space::S2.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
                    }
                    typeset(text(move || name(at)), text::LABEL).uppercase().text_color(color::foreground).bind_transform(TransformKind::TranslateY, &rise)
                })),
        )
        .child(view().bind_transform(TransformKind::Rotate, &turn).child(icon().glyph(IconGlyph::ChevronDown).size(Size::Small)));
    nsh_base::menu()
        .open(move || Some(open.get()))
        .on_open_change(move |e: &nsh_base::MenuEvent| {
            if let nsh_base::MenuEvent::OpenChange(next, _) = e {
                open.set(*next);
            }
        })
        .placement(Placement::Bottom)
        .align(Align::Start)
        .offset(space::S1)
        .popup_style(popup)
        .popup_starting_style(popup_away)
        .popup_ending_style(popup_away)
        .trigger(key)
        .child(view().accessible(true).role(AccessibilityRole::Group).label(props.label).min_w(space::S9 * 4.0).py(space::S1).child(dynamic(move || view().children((0..props.items.with(Vec::len)).map(row)))))
}
