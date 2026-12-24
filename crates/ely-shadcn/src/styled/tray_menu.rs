//! 0290 TrayMenu: an app's live status in the system tray with a menu of actions, and the same button and menu in the window.

use nsh_core::{
    desktop::TrayTitleRun,
    element::desktop::{MenuItem as TrayItem, set_tray, tray},
    prelude::*,
};

use crate::{
    ButtonVariant, IconGlyph, IconVariant, Size,
    adaptive::touch_height,
    icon, menu_item,
    styled::{
        button::face,
        look::{popup, popup_away, says, told, turn},
        text::typeset,
    },
    tokens::{color, motion, opacity, radius, size, space, stroke, text},
};

/// The look of a [`TrayMenu`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TrayMenuVariant {
    /// A button with the status in words.
    #[default]
    Default,
    /// A square button with the live dot alone; the words head the menu.
    Icon,
}

/// The props of [`TrayMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TrayMenuProps {
    /// What screen readers call the button.
    pub label: Prop<SharedString>,
    /// What the system shows over the tray icon under a pointer: the app's name.
    #[prop(default)]
    pub tooltip: Prop<SharedString>,
    /// The status in a few words.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The menu's actions; the last one, which quits, stands apart.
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

/// The least width of the menu.
const MENU: Points = px(space::S16.0 * 3.0);

/// The dot pulses while the menu is closed; the system tray, where there is one, carries the same words and actions.
#[component]
pub fn TrayMenu(props: TrayMenuProps, cx: Scope<TrayMenuEvent>) -> impl IntoElement {
    let bare = move || props.variant.get() == TrayMenuVariant::Icon;
    let shown = told(props.items);
    effect(move || {
        let items = props.items.get();
        let last = shown.with(Vec::len).saturating_sub(1);
        let entries = shown.get().into_iter().enumerate().flat_map(|(at, i)| {
            let entry = TrayItem::new(items[i].to_string()).on_select(move || cx.emit(TrayMenuEvent::Select(i as u32)));
            if at == last && at > 0 { vec![TrayItem::separator(), entry] } else { vec![entry] }
        });
        set_tray(tray().tooltip(props.tooltip.get().to_string()).title([TrayTitleRun::new(props.title.get().to_string())]).menu(entries));
    });
    let open = signal(false);
    let pulse = animated_value(1.0);
    effect(move || {
        if open.get() || reduce_motion() {
            pulse.set(1.0);
        } else {
            pulse.keyframes([Keyframe::new(1.0), Keyframe::new(opacity::LOW), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).infinite());
        }
    });
    let dot = move || view().size(space::S2).flex_shrink(0.0).rounded(radius::FULL).bg(color::success).bind_opacity(&pulse);
    let said = move || props.title.with(|t| says(t));
    let words = move || typeset(text(props.title).number_of_lines(1), text::LABEL).flex_shrink(1.0);
    let trigger = nsh_base::button()
        .accessibility_label(move || Some(props.label.get()))
        .accessibility_description(props.title)
        .self_start()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(space::S2)
        .h(touch_height(size::CONTROL_SMALL))
        .max_w(relative(1.0))
        .min_w(touch_height(size::CONTROL_SMALL))
        .px(move || if bare() { space::S0 } else { space::S3 });
    let trigger = face(trigger, || ButtonVariant::Outline)
        .child(dot())
        .child(when(move || !bare() && said(), words))
        .child(when(move || !bare(), move || turn(view(), open).child(icon().glyph(IconGlyph::ChevronDown).variant(IconVariant::Muted).size(Size::Small))));
    let rule = || view().h(stroke::BORDER).mx(-space::S1).my(space::S1).bg(color::border);
    let row = move |(at, i): (usize, usize)| {
        let item = menu_item().label(move || props.items.with(|t| t.get(i).cloned().unwrap_or_default())).on_select(move || cx.emit(TrayMenuEvent::Select(i as u32)));
        view().children((at > 0 && at + 1 == shown.with(Vec::len)).then(rule)).child(item)
    };
    let head = when(move || bare() && said(), move || view().child(view().flex_row().items_center().gap(space::S2).px(space::S2).py(space::S1_5).child(dot()).child(words())).child(rule()));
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
        .trigger(trigger)
        .child(view().min_w(MENU).child(head).child(dynamic(move || shown.get().into_iter().enumerate().map(row).collect::<Vec<_>>())))
}
