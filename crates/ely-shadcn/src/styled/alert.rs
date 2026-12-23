//! 0081 Alert: a notice in the page, its severity told by an icon, with an action and a dismiss button.

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{
        button::{ButtonVariant, button},
        icon::{IconGlyph, icon},
        icon_button::{IconButtonVariant, icon_button},
        text::typeset,
    },
    tokens::{color, radius, size, space, stroke, text},
};

/// The severity of an [`Alert`]; `info` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AlertVariant {
    /// Something to know.
    #[default]
    Info,
    /// Something that worked.
    Success,
    /// Something to look at soon.
    Warning,
    /// Something that failed.
    Destructive,
}

/// The props of [`Alert`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertProps {
    /// The title.
    pub title: Prop<SharedString>,
    /// The description under it; empty shows none.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The action button's label; empty shows no button.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// What screen readers call the dismiss button; empty shows no button.
    #[prop(default)]
    pub dismiss: Prop<SharedString>,
    /// The severity: the icon and its color.
    #[prop(default)]
    pub variant: Prop<AlertVariant>,
}

/// What an [`Alert`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlertEvent {
    /// The action button was pressed.
    Action,
    /// The dismiss button was pressed; the app takes the alert away.
    Dismiss,
}

/// The height of a notice's first line: that of the buttons across from its title.
const LINE: Points = size::CONTROL_SMALL;

/// Under this width the action stands below the words.
const NARROW: f32 = space::S16.0 * 6.0;

/// The icon of `severity` in its color, on the line of the title.
pub(crate) fn severity_mark(severity: impl Fn() -> AlertVariant + Copy + 'static) -> View {
    let glyph = move || match severity() {
        AlertVariant::Info => IconGlyph::Info,
        AlertVariant::Success => IconGlyph::Success,
        AlertVariant::Warning => IconGlyph::Warning,
        AlertVariant::Destructive => IconGlyph::Alert,
    };
    let tone = move || match severity() {
        AlertVariant::Info => color::info(),
        AlertVariant::Success => color::success(),
        AlertVariant::Warning => color::warning(),
        AlertVariant::Destructive => color::destructive(),
    };
    view().h(LINE).justify_center().text_color(tone).child(icon().glyph(glyph).size(Size::Small))
}

/// The title of a notice and its description, the title in the middle of the first line.
pub(crate) fn words(title: Prop<SharedString>, body: Prop<SharedString>) -> View {
    view()
        .py((LINE - text::LABEL.line_height) / 2.0)
        .gap(space::S0_5)
        .child(typeset(text(title), text::LABEL))
        .child(dynamic(move || (!body.with(|b| b.is_empty())).then(|| typeset(text(body), text::BODY).text_color(color::muted_foreground))))
}

/// The dismiss button of a notice, named `label`; its glyph ends where the notice's padding starts.
pub(crate) fn dismisser(label: Prop<SharedString>, press: impl Fn() + Copy + 'static) -> AnyElement {
    dynamic(move || {
        let button = || icon_button().glyph(IconGlyph::Close).label(label).variant(IconButtonVariant::Ghost).size(Size::Small);
        (!label.with(|l| l.trim().is_empty())).then(|| button().mr(-space::S2).on_press(press))
    })
}

/// A notice screen readers hear as an alert; where there is little room its action moves under the words.
#[component]
pub fn Alert(props: AlertProps, cx: Scope<AlertEvent>) -> impl IntoElement {
    let narrow = signal(false);
    let action = dynamic(move || {
        (!props.action.with(|a| a.trim().is_empty())).then(|| {
            view()
                .flex_row()
                .style_when(move || narrow.get(), |s| s.pt(space::S1).pb(space::S1_5))
                .child(button().label(props.action).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(AlertEvent::Action)))
        })
    });
    view()
        .role(AccessibilityRole::Alert)
        .w_full()
        .on_layout(move |frame: &Bounds<Points>| narrow.set(frame.size.width.0 < NARROW))
        .flex_row()
        .items_start()
        .gap(space::S3)
        .px(space::S4)
        .py(space::S1_5)
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(color::card)
        .text_color(color::card_foreground)
        .child(severity_mark(move || props.variant.get()))
        .child(
            view()
                .flex_1()
                .min_w(space::S0)
                .style_when(move || !narrow.get(), |s| s.flex_row().gap(space::S4))
                .child(words(props.title, props.body).style_when(move || !narrow.get(), |s| s.flex_1()))
                .child(action),
        )
        .child(dismisser(props.dismiss, move || cx.emit(AlertEvent::Dismiss)))
}
