//! 0185 ActionSheet: what can be done with one thing, a list of actions with cancel set apart.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        alert_dialog::{Passage, compact},
        icon::{IconGlyph, icon},
        look::{ringed, scrim, scrim_style},
        text::typeset,
    },
    tokens::{color, radius, shadow, size, space, stroke, text},
};

/// The look of an [`ActionSheet`]; `grouped` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ActionSheetVariant {
    /// The cancel button in a block of its own under the actions.
    #[default]
    Grouped,
    /// The cancel button last in the one block.
    Joined,
}

/// The props of [`ActionSheet`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ActionSheetProps {
    /// Shown while true; the app sets it to false on `select` and on `cancel`.
    #[prop(default)]
    pub open: Prop<bool>,
    /// What the actions act on.
    pub title: Prop<SharedString>,
    /// The line under the title; empty shows none.
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// The actions' labels, in order.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// The label of the action that deletes or cannot be undone: it gets a warning mark and the destructive color.
    #[prop(default)]
    pub danger: Prop<SharedString>,
    /// The cancel button's label; empty shows no button.
    #[prop(default)]
    pub cancel: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ActionSheetVariant>,
}

/// What an [`ActionSheet`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ActionSheetEvent {
    /// An action was chosen: its index.
    #[args(index)]
    Select(u32),
    /// The cancel button, Escape, the back button, a press beside it or a swipe down closed it.
    Cancel,
}

/// The widest it gets.
const WIDTH: f32 = 6.0 * space::S16.0;

/// A modal list; on phones it rises from the bottom edge and leaves by it, on wider screens it grows in at the middle.
#[component]
pub fn ActionSheet(props: ActionSheetProps, cx: Scope<ActionSheetEvent>) -> impl IntoElement {
    let joined = move || props.variant.get() == ActionSheetVariant::Joined;
    let cancellable = move || !props.cancel.with(|c| c.is_empty());
    // A second press while it leaves chooses nothing.
    let report = move |event: ActionSheetEvent| {
        if props.open.get_untracked() {
            cx.emit(event);
        }
    };
    // The row of an action, or of cancel.
    let row = move |action: Option<usize>| {
        let name = move || match action {
            Some(i) => props.actions.with(|a| a.get(i).cloned().unwrap_or_default()),
            None => props.cancel.get(),
        };
        let danger = move || action.is_some() && props.danger.with(|d| !d.is_empty() && *d == name());
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(name()))
            .on_press(move || report(action.map_or(ActionSheetEvent::Cancel, |i| ActionSheetEvent::Select(i as u32))))
            .flex_row()
            .items_center()
            .justify_center()
            .gap(space::S2)
            .min_h(touch_height(size::CONTROL_LARGE))
            .px(space::S4)
            .text_color(move || if danger() { color::destructive() } else { color::popover_foreground() })
            .hover(|s| s.bg(color::accent))
            .active(|s| s.bg(color::accent))
            .focus_visible(|s| ringed(s).ring_inset())
            .child(dynamic(move || danger().then(|| icon().glyph(IconGlyph::Warning).size(Size::Small))))
            .child(typeset(text(name).number_of_lines(1), text::LABEL))
    };
    let ruled = |row: AnyElement| view().border_t(stroke::BORDER).border_color(color::border).child(row);
    let block = || {
        view()
            .w_full()
            .rounded(radius::XL)
            .border(stroke::BORDER)
            .border_color(color::border)
            .bg(color::popover)
            .shadow(shadow::LG)
            .overflow_hidden()
    };
    let list = move || {
        let head = view()
            .items_center()
            .gap(space::S1)
            .px(space::S4)
            .py(space::S3)
            .child(typeset(text(props.title), text::LABEL).text_center().role(AccessibilityRole::Header).text_color(color::popover_foreground))
            .child(dynamic(move || (!props.message.with(|m| m.is_empty())).then(|| typeset(text(props.message), text::BODY).text_center().text_color(color::muted_foreground))));
        // Each keeps the index the app gave it, whatever is empty before it.
        let named = move || props.actions.with(|a| (0..a.len()).filter(|i| !a[*i].is_empty()).collect::<Vec<_>>());
        let actions = dynamic(move || named().into_iter().map(|i| ruled(row(Some(i)).into_element())).collect::<Vec<_>>());
        view()
            .w_full()
            .flex_shrink(1.0)
            .gap(space::S2)
            .child(
                block()
                    .flex_shrink(1.0)
                    .child(head)
                    .child(scroll().flex_shrink(1.0).child(actions))
                    .child(dynamic(move || (joined() && cancellable()).then(|| ruled(row(None).into_element())))),
            )
            .child(dynamic(move || (!joined() && cancellable()).then(|| block().child(row(None)))))
    };
    let rising = move || {
        nsh_base::sheet()
            .open(move || Some(props.open.get()))
            .on_open_change(move |e: &nsh_base::SheetEvent| {
                if let nsh_base::SheetEvent::OpenChange(false, _) = e {
                    cx.emit(ActionSheetEvent::Cancel);
                }
            })
            .accessibility_label(move || Some(props.title.get()))
            .close_on_swipe(true)
            .backdrop_style(scrim_style)
            .popup_style(|s| s.w_full().max_h(relative(1.0)).px(space::S4).pt_safe_area_plus(space::S4).pb_safe_area_plus(space::S4))
            .child(list())
    };
    let growing = move || {
        let passage = Passage::new(props.open);
        when(
            move || passage.mounted.get(),
            move || {
                nsh_base::dialog()
                    .label(props.title)
                    .animation(ModalAnimation::None)
                    .on_cancel(move || report(ActionSheetEvent::Cancel))
                    .child(
                        view()
                            .flex_1()
                            .items_center()
                            .justify_center()
                            .p(space::S4)
                            .child(scrim().bind_opacity(&passage.shown).on_press(move || report(ActionSheetEvent::Cancel)))
                            .child(passage.grown(view().w_full().max_w(px(WIDTH)).max_h(relative(1.0)).flex_shrink(1.0)).child(list())),
                    )
            },
        )
    };
    dynamic(move || if compact() { rising().into_element() } else { growing().into_element() })
}
