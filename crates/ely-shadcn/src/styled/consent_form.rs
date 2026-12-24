//! 0140 ConsentForm: terms to read to their end, a box to agree with them, accept and decline.

use nsh_core::{FadingEdge, prelude::*};

use crate::{
    ButtonVariant, button, checkbox,
    motion::animate,
    styled::{
        form::{frame, head},
        look::{named, ringed, says},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`ConsentForm`]; `card` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ConsentFormVariant {
    /// A card.
    #[default]
    Card,
    /// No frame, for a page or a dialog of its own.
    Plain,
}

/// The props of [`ConsentForm`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ConsentFormProps {
    /// The title; screen readers name the terms by it.
    pub title: Prop<SharedString>,
    /// The terms, a paragraph each; new terms must be read and agreed with again.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// The label of the box that must be checked; it can be once the terms are read. Empty shows and asks for none.
    pub required: Prop<SharedString>,
    /// The label of a box that may be checked; empty shows none.
    #[prop(default)]
    pub optional: Prop<SharedString>,
    /// The label of the button that accepts; it takes presses once the terms are read and the box is checked. Empty shows no button.
    pub accept: Prop<SharedString>,
    /// The label of the button that declines; empty shows no button.
    pub decline: Prop<SharedString>,
    /// The line beside the buttons until the terms are read; empty shows none.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ConsentFormVariant>,
}

/// What a [`ConsentForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConsentFormEvent {
    /// The accept button was pressed: whether the optional box is checked.
    #[args(optional)]
    Accept(bool),
    /// The decline button was pressed.
    Decline,
}

/// How near its end the terms count as read.
const SLACK: f32 = space::S2.0;

/// Terms that fit their box count as read; longer ones fade out at its foot until they are scrolled to the end.
#[component]
pub fn ConsentForm(props: ConsentFormProps, cx: Scope<ConsentFormEvent>) -> impl IntoElement {
    let (reached, agreed, extra) = (signal(false), signal(false), signal(false));
    let (seen, whole) = (signal(0.0_f32), signal(0.0_f32));
    let read = computed(move || reached.get() || (whole.get() > 0.0 && whole.get() <= seen.get() + SLACK));
    effect(move || {
        props.terms.with(|_| ());
        reached.set(false);
        agreed.set(false);
    });
    // A box that goes is unchecked.
    effect(move || if !props.optional.with(|o| says(o)) { extra.set(false) });
    effect(move || if !props.required.with(|r| says(r)) { agreed.set(false) });
    let waiting = animated_value(1.0);
    effect(move || animate(&waiting, if read.get() { 0.0 } else { 1.0 }, motion::BASE, motion::OUT));
    let term = |words: ReadSignal<SharedString>, _: ReadSignal<usize>| typeset(text(words), text::BODY).text_color(color::muted_foreground);
    let terms = scroll()
        .role(AccessibilityRole::Region)
        .label(props.title)
        .h(space::S16 * 3.0)
        .focusable(true)
        .fading_edge_length(|| FadingEdge { start: space::S0, end: space::S10 })
        .on_layout(move |b: &Bounds<Points>| seen.set(b.size.height.0))
        .on_scroll(move |e: &ScrollEvent| {
            if e.offset.y.0 + e.size.height.0 >= e.content_size.height.0 - SLACK {
                reached.set(true);
            }
        })
        .child(view().gap(space::S3).p(space::S4).on_layout(move |b: &Bounds<Points>| whole.set(b.size.height.0)).child(each(move || props.terms.with(|t| t.iter().filter(|t| says(t)).cloned().collect::<Vec<_>>()), SharedString::clone, term)));
    // The frame stands around the scroll view, whose own border would scroll with the terms on the web.
    let terms = view().rounded(radius::LG).border(stroke::BORDER).border_color(color::border).focus_within(ringed).child(terms);
    // On touch screens the boxes stand as far apart as their touch areas reach.
    let boxes = view()
        .gap(if is_desktop() { space::S3 } else { space::S6 })
        .child(named(move || props.required.get(), move || checkbox().label(props.required).checked(agreed).disabled(Prop::bind(move || !read.get())).on_change(move |on: &bool| agreed.set(*on))))
        .child(when(move || props.optional.with(|o| says(o)), move || checkbox().label(props.optional).checked(extra).on_change(move |on: &bool| extra.set(*on))));
    let hint = named(move || props.hint.get(), move || {
        typeset(text(props.hint), text::BODY)
            .flex_1()
            .min_w(space::S16 * 2.0)
            .text_color(color::muted_foreground)
            .bind_opacity(&waiting)
            .accessibility_elements_hidden(move || read.get())
    });
    let buttons = view()
        .flex_row()
        .flex_wrap()
        .justify_end()
        .max_w(relative(1.0))
        .gap_x(space::S2)
        .gap_y(if is_desktop() { space::S2 } else { space::S3 })
        .ml(auto())
        .child(when(move || props.decline.with(|d| says(d)), move || button().label(props.decline).variant(ButtonVariant::Outline).on_press(move || cx.emit(ConsentFormEvent::Decline))))
        .child(named(move || props.accept.get(), move || {
            button()
                .label(props.accept)
                .disabled(Prop::bind(move || !(read.get() && (agreed.get() || !props.required.with(|r| says(r))))))
                .on_press(move || cx.emit(ConsentFormEvent::Accept(extra.get_untracked())))
        }));
    frame(view(), move || props.variant.get() == ConsentFormVariant::Plain)
        .role(AccessibilityRole::Group)
        .label(props.title)
        .max_w(space::S16 * 8.0)
        .child(head(props.title, Prop::from(SharedString::default())))
        .child(terms)
        .child(boxes)
        .child(view().flex_row().flex_wrap().items_center().gap(space::S3).child(hint).child(buttons))
}
