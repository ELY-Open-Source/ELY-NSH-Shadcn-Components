//! 0197 InlineConfirm: a button that turns into its own question, for what needs a second thought but no dialog.

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    motion::{animate, spring},
    styled::{
        button::{ButtonVariant, button, height},
        icon::{IconGlyph, icon},
        look::{either, named, says},
        text::typeset,
        toolbar::apart,
    },
    tokens::{color, motion, space, text},
};

/// The look of the confirm button of an [`InlineConfirm`]; `destructive` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum InlineConfirmVariant {
    /// In the destructive color: deletes or cannot be undone.
    #[default]
    Destructive,
    /// In the primary color.
    Primary,
}

/// The props of [`InlineConfirm`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InlineConfirmProps {
    /// The button's label.
    pub action: Prop<SharedString>,
    /// The question that takes its place.
    #[prop(default)]
    pub prompt: Prop<SharedString>,
    /// The confirm button's label.
    #[prop(default)]
    pub confirm: Prop<SharedString>,
    /// The cancel button's label.
    #[prop(default)]
    pub cancel: Prop<SharedString>,
    /// The words that stay once it is confirmed.
    #[prop(default)]
    pub done: Prop<SharedString>,
    /// The look of the confirm button.
    #[prop(default)]
    pub variant: Prop<InlineConfirmVariant>,
    /// The height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What an [`InlineConfirm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InlineConfirmEvent {
    /// The confirm button was pressed.
    Confirm,
    /// The cancel button or Escape answered no; the button is back.
    Cancel,
}

/// Where it stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Idle,
    Asking,
    Done,
}

/// What takes a place comes in from its right; the keyboard focus goes to the cancel button and back.
#[component]
pub fn InlineConfirm(props: InlineConfirmProps, cx: Scope<InlineConfirmEvent>) -> impl IntoElement {
    let stage = signal(Stage::Idle);
    let (action, cancel, confirm) = (element_ref(), element_ref(), element_ref());
    let turn = move |next: Stage, focus: Option<ElementRef>| {
        stage.set(next);
        // Once the button is there.
        after_answer(move || {
            if let Some(button) = focus {
                button.focus();
            }
        });
    };
    let keep = move || {
        turn(Stage::Idle, Some(action));
        cx.emit(InlineConfirmEvent::Cancel);
    };
    // Without words of its own the answer is the action again, so that a question always has one.
    let answer = move || either(props.confirm.get(), || props.action.get());
    let first = stored(true);
    let place = move || {
        let come = animated_value(1.0);
        if !first.replace(false) {
            come.set(0.0);
            animate(&come, 1.0, motion::BASE, motion::OUT);
        }
        view()
            .min_h(move || height(props.size.get()))
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(space::S2)
            .bind_opacity(&come)
            .bind_transform(TransformKind::TranslateX, &come.interpolate(&[0.0, 1.0], &[space::S2.0, 0.0]))
    };
    let idle = move || place().child(button().element_ref(&action).label(props.action).variant(ButtonVariant::Outline).size(props.size).on_press(move || turn(Stage::Asking, Some(if props.cancel.with_untracked(|c| says(c)) { cancel } else { confirm }))));
    let asking = move || {
        on_key_with("escape", KeyOptions { when: When::Always, ..KeyOptions::default() }, move |_| keep());
        let look = move || if props.variant.get() == InlineConfirmVariant::Destructive { ButtonVariant::Destructive } else { ButtonVariant::Default };
        place()
            .role(AccessibilityRole::Group)
            .label(props.prompt)
            .child(when(move || props.prompt.with(|p| says(p)), move || typeset(text(props.prompt), text::LABEL).flex_shrink(1.0).pr(space::S1).text_color(color::foreground)))
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .max_w(relative(1.0))
                    .gap_x(space::S2)
                    .gap_y(move || apart(height(props.size.get())))
                    .child(named(move || props.cancel.get(), move || button().element_ref(&cancel).label(props.cancel).variant(ButtonVariant::Outline).size(props.size).on_press(keep)))
                    .child(named(answer, move || {
                        button().element_ref(&confirm).label(Prop::bind(answer)).variant(look).size(props.size).on_press(move || {
                            turn(Stage::Done, None);
                            cx.emit(InlineConfirmEvent::Confirm);
                        })
                    })),
            )
    };
    let done = move || {
        let pop = animated_value(0.0);
        spring(&pop, 1.0, motion::SNAP);
        place()
            .role(AccessibilityRole::Status)
            .label(props.done)
            .child(view().text_color(color::success).bind_transform(TransformKind::Scale, &pop).child(icon().glyph(IconGlyph::Success).size(Size::Small)))
            .child(when(move || props.done.with(|d| says(d)), move || typeset(text(props.done), text::LABEL).flex_shrink(1.0).text_color(color::foreground)))
    };
    view().self_start().max_w(relative(1.0)).child(dynamic(move || match stage.get() {
        Stage::Idle => idle(),
        Stage::Asking => asking(),
        Stage::Done => done(),
    }))
}
