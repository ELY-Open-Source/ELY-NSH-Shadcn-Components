//! 0182 AlertDialog: a question that has to be answered before work goes on, and what the answer does.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    motion::animate,
    styled::{
        button::{ButtonVariant, button},
        icon::{IconGlyph, IconVariant, icon},
        look::{named, says, scrim},
        text::typeset,
    },
    tokens::{color, motion, opacity, radius, shadow, size, space, stroke, text},
};

/// The look of an [`AlertDialog`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AlertDialogVariant {
    /// The confirm button in the primary color.
    #[default]
    Default,
    /// A warning mark beside the question and the confirm button in the destructive color, for what cannot be undone.
    Destructive,
}

/// The props of [`AlertDialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDialogProps {
    /// Shown while true; the app sets it to false on `confirm` and on `cancel`.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The question.
    pub title: Prop<SharedString>,
    /// What the answer does; empty shows none.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The confirm button's label.
    #[prop(default)]
    pub confirm: Prop<SharedString>,
    /// The cancel button's label; this button has the keyboard focus as the dialog opens.
    #[prop(default)]
    pub cancel: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AlertDialogVariant>,
}

/// What an [`AlertDialog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlertDialogEvent {
    /// The confirm button was pressed.
    Confirm,
    /// The cancel button, Escape or the back button answered no.
    Cancel,
}

/// How much smaller a panel in the middle of the screen starts and ends.
const AWAY: f32 = 0.95;

/// The widest the panel gets.
const WIDTH: f32 = 8.0 * space::S16.0;

/// Whether the window is as narrow as a phone's.
pub(crate) fn compact() -> bool {
    horizontal_size_class() == SizeClass::Compact
}

/// A modal's way in and out: it stays mounted until it has left, `shown` going from 0 to 1 and back.
#[derive(Clone, Copy)]
pub(crate) struct Passage {
    pub(crate) mounted: Signal<bool>,
    pub(crate) shown: AnimatedValue,
}

impl Passage {
    /// The passage of a modal that is open while `open` holds; it takes no time while motion is reduced.
    pub(crate) fn new(open: Prop<bool>) -> Self {
        let (mounted, shown) = (signal(false), animated_value(0.0));
        effect(move || {
            let open = open.get();
            untracked(|| {
                if open {
                    mounted.set(true);
                    animate(&shown, 1.0, motion::BASE, motion::OUT);
                } else if reduce_motion() {
                    shown.set(0.0);
                    mounted.set(false);
                } else if mounted.get() {
                    let end = shown.timing(0.0, motion::FAST, motion::IN);
                    spawn(async move {
                        // Not when it was opened again on its way out.
                        if end.await {
                            mounted.set(false);
                        }
                    });
                }
            });
        });
        Self { mounted, shown }
    }

    /// `element` fading and growing in, and out again.
    pub(crate) fn grown(self, element: View) -> View {
        element.bind_opacity(&self.shown).bind_transform(TransformKind::Scale, &self.shown.interpolate(&[0.0, 1.0], &[AWAY, 1.0]))
    }
}

/// A modal a press beside it leaves open while it has a button; on phones its words are centered and its buttons stand one over the other.
#[component]
pub fn AlertDialog(props: AlertDialogProps, cx: Scope<AlertDialogEvent>) -> impl IntoElement {
    let destructive = move || props.variant.get() == AlertDialogVariant::Destructive;
    let passage = Passage::new(props.open);
    // A second press while it leaves answers nothing.
    let answer = move |event: AlertDialogEvent| {
        if props.open.get_untracked() {
            cx.emit(event);
        }
    };
    when(
        move || passage.mounted.get(),
        move || {
            let mark = dynamic(move || {
                destructive().then(|| {
                    view()
                        .size(size::CONTROL_LARGE)
                        .items_center()
                        .justify_center()
                        .rounded(radius::FULL)
                        .bg(|| color::destructive().opacity(opacity::TINT))
                        .child(icon().glyph(IconGlyph::Warning).variant(IconVariant::Destructive))
                })
            });
            let words = view()
                .gap(space::S1_5)
                .style_when(|| !compact(), |s| s.flex_1())
                .child(typeset(text(props.title), text::H3).role(AccessibilityRole::Header).text_color(color::foreground).style_when(compact, |s| s.text_center()))
                .child(dynamic(move || {
                    props.body.with(|b| says(b)).then(|| typeset(text(props.body), text::BODY).text_color(color::muted_foreground).style_when(compact, |s| s.text_center()))
                }));
            let answers = view()
                .style_with(move |s| if compact() { s.flex_col_reverse() } else { s.flex_row().justify_end() })
                .gap(space::S2)
                .child(named(move || props.cancel.get(), move || button().label(props.cancel).variant(ButtonVariant::Outline).on_press(move || answer(AlertDialogEvent::Cancel))))
                .child(named(move || props.confirm.get(), move || {
                    button()
                        .label(props.confirm)
                        .variant(move || if destructive() { ButtonVariant::Destructive } else { ButtonVariant::Default })
                        .on_press(move || answer(AlertDialogEvent::Confirm))
                }));
            let panel = view()
                .w_full()
                .max_w(px(WIDTH))
                .gap(space::S4)
                .p(space::S6)
                .rounded(radius::LG)
                .border(stroke::BORDER)
                .border_color(color::border)
                .bg(color::background)
                .shadow(shadow::LG)
                .child(view().style_with(move |s| if compact() { s.gap(space::S4).items_center() } else { s.gap(space::S6).flex_row() }).child(mark).child(words))
                .child(answers);
            nsh_base::dialog()
                .role(AccessibilityRole::AlertDialog)
                .label(props.title)
                .accessibility_description(props.body)
                .close_on_backdrop_press(false)
                .animation(ModalAnimation::None)
                .on_cancel(move || answer(AlertDialogEvent::Cancel))
                .child(
                    view()
                        .flex_1()
                        .items_center()
                        .justify_center()
                        .p(space::S4)
                        // Only where it has no button does a press beside it answer.
                        .child(scrim().bind_opacity(&passage.shown).on_press(move || {
                            if !untracked(|| says(&props.cancel.get()) || says(&props.confirm.get())) {
                                answer(AlertDialogEvent::Cancel);
                            }
                        }))
                        .child(passage.grown(view().w_full().items_center()).child(panel)),
                )
        },
    )
}
