//! 0185 ActionSheet: the actions open for one thing, in a stack of keys with the destructive one marked, cancel set apart (reference image 2 key bank, image 7 KILLSWITCH row).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::state_transition,
    styled::{dialog::hatched, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of an [`ActionSheet`]; `grouped` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ActionSheetVariant {
    /// The cancel key in its own block under the actions.
    #[default]
    Grouped,
    /// The cancel key last in the one block.
    Joined,
}

/// The props of [`ActionSheet`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ActionSheetProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// What the actions act on.
    pub title: Prop<SharedString>,
    /// The line under the title.
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// The actions.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// The destructive action, by name.
    #[prop(default)]
    pub danger: Prop<SharedString>,
    /// The cancel key.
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
    /// The cancel key, Escape, the backdrop or the back button closed it.
    Cancel,
}

/// An action sheet: on a phone it rises from the bottom edge, on a wide screen it drops in at the centre.
#[component]
pub fn ActionSheet(props: ActionSheetProps, cx: Scope<ActionSheetEvent>) -> impl IntoElement {
    let joined = move || props.variant.get() == ActionSheetVariant::Joined;
    let key = move |at: Option<usize>| {
        let name = move || match at {
            Some(i) => props.actions.with(|a| a.get(i).cloned().unwrap_or_default()),
            None => props.cancel.get(),
        };
        let danger = move || at.is_some() && props.danger.with(|d| *d == name());
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(name()))
            .on_press(move || match at {
                Some(i) => cx.emit(ActionSheetEvent::Select(i as u32)),
                None => cx.emit(ActionSheetEvent::Cancel),
            })
            .flex_row()
            .items_center()
            .justify_center()
            .gap(space::S2)
            .h(touch_height(size::CONTROL_LARGE))
            .border_t(stroke::HAIRLINE)
            .border_color(color::border)
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.bg(color::muted))
            .child(view().size(space::S2).bg(color::accent).style_when(move || !danger(), |s| s.hidden()))
            .child(typeset(text(name), text::LABEL).uppercase().text_color(move || if danger() { color::accent() } else { color::foreground() }))
    };
    let block = || view().w_full().rounded(radius::STANDARD).border(stroke::BORDER).border_color(color::foreground).bg(color::card).overflow_hidden();
    when(
        move || props.open.get(),
        move || {
            let narrow = signal(true);
            let rise = animated_value(0.0);
            if !reduce_motion() {
                rise.keyframes([Keyframe::new(space::S6.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
            }
            let list = block()
                .child(
                    view()
                        .items_center()
                        .gap(space::S1)
                        .p(space::S4)
                        .child(typeset(text(props.title), text::LABEL).uppercase().text_center().role(AccessibilityRole::Header).text_color(color::foreground))
                        .child(typeset(text(props.message), text::BODY).text_center().text_color(color::muted_foreground)),
                )
                .child(dynamic(move || {
                    view().children((0..props.actions.with(Vec::len)).map(move |i| key(Some(i))))
                }))
                .child(view().style_when(move || !joined(), |s| s.hidden()).child(key(None)));
            let panel = view()
                .w_full()
                .max_w(space::S9 * 6.0)
                .gap(space::S2)
                // Swallows presses so they do not reach the backdrop; neither a Tab stop nor an element screen readers meet.
                .focusable(false)
                .accessible(false)
                .on_press(|| {})
                .bind_transform(TransformKind::TranslateY, &rise)
                .child(list)
                .child(block().style_when(joined, |s| s.hidden()).child(key(None)));
            nsh_base::dialog()
                .label(props.title)
                .animation(move || if reduce_motion() { ModalAnimation::None } else { ModalAnimation::Fade })
                .on_cancel(move || cx.emit(ActionSheetEvent::Cancel))
                .child(
                    view()
                        .flex_1()
                        .items_center()
                        .justify_center()
                        .p(space::S3)
                        .on_layout(move |b: &Bounds<Points>| narrow.set(b.size.width.0 < space::S9.0 * 9.0))
                        .style_when(move || narrow.get(), |s| s.justify_end())
                        // Closes on a press but stays out of the Tab order and away from screen readers, as Dialog's does.
                        .child(hatched().focusable(false).accessibility_elements_hidden(true).on_press(move || cx.emit(ActionSheetEvent::Cancel)))
                        .child(panel),
                )
        },
    )
}
