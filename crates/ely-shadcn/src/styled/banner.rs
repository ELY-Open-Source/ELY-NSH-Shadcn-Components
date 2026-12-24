//! 0192 Banner: one message about the whole app across the top of its page, with a link and a close button.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::{touch_height, touch_min, touch_slop},
    motion::state_transition,
    styled::{
        icon::{IconGlyph, icon},
        look::{ringed, says},
        notification::Arrival,
        text::typeset,
    },
    tokens::{color, opacity, radius, size, space, stroke, text},
};

/// The look of a [`Banner`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BannerVariant {
    /// Filled in the primary color: an announcement.
    #[default]
    Default,
    /// A warning triangle on a tint of its color: something to look at soon.
    Warning,
}

/// The props of [`Banner`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BannerProps {
    /// The message.
    pub message: Prop<SharedString>,
    /// The link's words; empty shows no link.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// What screen readers call the close button; empty shows no button.
    #[prop(default)]
    pub dismiss: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BannerVariant>,
}

/// What a [`Banner`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BannerEvent {
    /// The link was pressed.
    Action,
    /// The close button was pressed and the banner has left; the app takes it away.
    Dismiss,
}

/// The height of its first line: that of the close button.
const LINE: Points = size::CONTROL_SMALL;

/// A strip screen readers hear as an alert; it slides in from the top edge and leaves by it.
#[component]
pub fn Banner(props: BannerProps, cx: Scope<BannerEvent>) -> impl IntoElement {
    let warning = move || props.variant.get() == BannerVariant::Warning;
    let ink = move || if warning() { color::foreground() } else { color::primary_foreground() };
    let arrival = Arrival::new(true);
    let press = move |label: Prop<SharedString>, act: fn(Arrival, Scope<BannerEvent>)| {
        let button = nsh_base::button()
            .accessibility_label(move || Some(label.get()))
            .on_press(move || act(arrival, cx))
            .group()
            .flex_row()
            .items_center()
            .rounded(radius::SM)
            .text_color(ink)
            .focus_visible(|s| ringed(s).ring_color(ink));
        state_transition(button)
    };
    let link = dynamic(move || {
        props.action.with(|a| says(a)).then(|| {
            press(props.action, |_, cx| cx.emit(BannerEvent::Action))
                .min_h(touch_height(LINE))
                .min_w(touch_min())
                .gap(space::S1)
                .child(
                    typeset(text(props.action).number_of_lines(1), text::LABEL)
                        .underline()
                        .underline_offset(space::S1)
                        .text_decoration_color(AdaptiveColor::TRANSPARENT)
                        .group_hover(move |s| s.text_decoration_color(ink)),
                )
                .child(icon().glyph(IconGlyph::ArrowRight).size(Size::Small))
        })
    });
    let close = dynamic(move || {
        props.dismiss.with(|d| says(d)).then(|| {
            press(props.dismiss, |arrival, cx| arrival.leave(move || cx.emit(BannerEvent::Dismiss)))
                .hit_slop(touch_slop(nsh_core::Size::new(LINE, LINE)))
                .justify_center()
                .size(LINE)
                .hover(move |s| s.bg(move || ink().opacity(opacity::TINT)))
                .child(icon().glyph(IconGlyph::Close).size(Size::Small))
        })
    });
    let mark = dynamic(move || {
        warning().then(|| view().h(LINE).justify_center().text_color(color::warning).child(icon().glyph(IconGlyph::Warning).size(Size::Small)))
    });
    let words = view()
        .flex_1()
        .min_w(space::S0)
        .flex_row()
        .flex_wrap()
        .gap_x(space::S4)
        .style_when(move || !warning(), |s| s.justify_center())
        .child(typeset(text(props.message), text::BODY).max_w(relative(1.0)).py((LINE - text::BODY.line_height) / 2.0).text_color(ink).style_when(move || !warning(), |s| s.text_center()))
        .child(link);
    let strip = view()
        .role(AccessibilityRole::Alert)
        .label(props.message)
        .w_full()
        .flex_row()
        .items_start()
        .gap(space::S3)
        .px(space::S4)
        .py(space::S1_5)
        .border_b(stroke::BORDER)
        .border_color(move || if warning() { color::border() } else { AdaptiveColor::TRANSPARENT })
        .bg(move || if warning() { color::warning().opacity(opacity::TINT) } else { color::primary() })
        .child(mark)
        .child(words)
        .child(close);
    arrival.bind(strip, space::S0, -space::S8)
}
