//! 0290 TrayMenu: the app's icon in the system tray with its readout and menu on the desktops, and the same strip and menu in the window everywhere (reference image 4 LCD readouts, image 3 DROPDOWN).

use nsh_core::{
    TransformKind,
    desktop::TrayTitleRun,
    element::desktop::{MenuItem as TrayItem, set_tray, tray},
    prelude::*,
};

use crate::{
    IconGlyph, MenuItemVariant, Size, icon,
    adaptive::touch_height,
    menu_item,
    motion::{animate, state_transition},
    styled::{select::{popup, popup_away}, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`TrayMenu`]; `strip` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TrayMenuVariant {
    /// An ink strip with the lamp and the readout.
    #[default]
    Strip,
    /// A square key with the lamp only; the readout heads the menu.
    Key,
}

/// The props of [`TrayMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TrayMenuProps {
    /// What screen readers call the key.
    pub label: Prop<SharedString>,
    /// The system tray icon's tooltip.
    #[prop(default)]
    pub tooltip: Prop<SharedString>,
    /// The readout beside the icon.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The menu's actions; the last one quits, set apart in red.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TrayMenuVariant>,
}

/// What a [`TrayMenu`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TrayMenuEvent {
    /// An action was chosen, here or in the system tray: its index.
    #[args(index)]
    Select(u32),
}

/// A tray menu: the lamp breathes while the menu is closed and holds lit while it is open, the strip's chevron turns, and the system tray carries the same readout and actions.
#[component]
pub fn TrayMenu(props: TrayMenuProps, cx: Scope<TrayMenuEvent>) -> impl IntoElement {
    let key = move || props.variant.get() == TrayMenuVariant::Key;
    effect(move || {
        let items = props.items.get();
        let last = items.len().saturating_sub(1);
        set_tray(
            tray()
                .tooltip(props.tooltip.get().to_string())
                .title([TrayTitleRun::new(props.title.get().to_string())])
                .menu(items.iter().enumerate().flat_map(|(i, item)| {
                    let entry = TrayItem::new(item.to_string()).destructive(i == last).on_select(move || cx.emit(TrayMenuEvent::Select(i as u32)));
                    if i == last && i > 0 { vec![TrayItem::separator(), entry] } else { vec![entry] }
                })),
        );
    });
    let open = signal(false);
    let (turn, lamp) = (animated_value(0.0), animated_value(1.0));
    effect(move || animate(&turn, if open.get() { std::f32::consts::PI } else { 0.0 }, motion::BASE, motion::OUT));
    effect(move || {
        if open.get() || reduce_motion() {
            lamp.set(1.0);
        } else {
            lamp.keyframes([Keyframe::new(1.0), Keyframe::new(0.4), Keyframe::new(1.0)], KeyframeTiming::new(motion::HOLD * 2.0).easing(motion::LINEAR).infinite());
        }
    });
    let trigger = move || {
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(props.label.get()))
            .flex_row()
            .items_center()
            .justify_center()
            .gap(space::S2)
            .self_start()
            .h(touch_height(size::CONTROL))
            .min_w(touch_height(size::CONTROL))
            .px(move || if key() { space::S0 } else { space::S3 })
            .rounded(radius::KEY)
            .border(stroke::BORDER)
            .border_color(move || if open.get() { color::accent() } else { color::foreground() })
            .bg(color::inverse)
            .focus_visible(|s| s.border_color(color::ring))
            .child(view().size(space::S2).bg(color::signal).bind_opacity(&lamp))
            .child(when(move || !key(), move || typeset(text(props.title), text::BODY).text_color(color::inverse_foreground)))
            .child(when(move || !key(), move || view().bind_transform(TransformKind::Rotate, &turn).text_color(color::inverse_foreground).child(icon().glyph(IconGlyph::ChevronDown).size(Size::Small))))
    };
    let rows = move || {
        let count = props.items.with(Vec::len);
        view()
            .min_w(space::S9 * 3.0)
            .py(space::S1)
            .child(when(key, move || {
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .px(space::S3)
                    .py(space::S2)
                    .border_b(stroke::HAIRLINE)
                    .border_color(color::border)
                    .child(view().size(space::S2).bg(color::accent))
                    .child(typeset(text(props.title), text::INPUT).text_color(color::foreground))
            }))
            .children((0..count).map(move |i| {
                let last = i + 1 == count && i > 0;
                view()
                    .border_t(if last { stroke::HAIRLINE } else { space::S0 })
                    .border_color(color::border)
                    .child(
                        menu_item()
                            .label(move || props.items.with(|t| t.get(i).cloned().unwrap_or_default()))
                            .variant(if last { MenuItemVariant::Destructive } else { MenuItemVariant::Plain })
                            .on_select(move || cx.emit(TrayMenuEvent::Select(i as u32))),
                    )
            }))
    };
    nsh_base::menu()
        .placement(Placement::Bottom)
        .align(Align::Start)
        .offset(space::S1)
        .popup_style(popup)
        .popup_starting_style(popup_away)
        .popup_ending_style(popup_away)
        .on_open_change(move |e: &nsh_base::MenuEvent| {
            if let nsh_base::MenuEvent::OpenChange(next, _) = e {
                open.set(*next);
            }
        })
        .trigger(trigger())
        .child(rows())
}
