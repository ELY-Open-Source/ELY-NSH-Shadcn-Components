//! 0186 Popover: a button that opens a small panel beside it, for detail or a quick setting without leaving the page.

use nsh_core::{element::StyleRefinement, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    styled::{
        button::{ButtonVariant, face, height},
        icon::{IconGlyph, IconVariant, icon},
        icon_button::{IconButtonVariant, icon_button},
        look::{either, popup, popup_away, says, turn},
        text::typeset,
    },
    tokens::{color, space, text},
};

/// The look of a [`Popover`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PopoverVariant {
    /// The title and the close button over the content, with room around them.
    #[default]
    Default,
    /// The content alone, up to the panel's edges, for a list or a calendar; `title` only names the panel for screen readers.
    Flush,
}

/// The props of [`Popover`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PopoverProps {
    /// The button's label.
    pub trigger: Prop<SharedString>,
    /// The panel's title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// What screen readers call the close button; empty shows no button.
    #[prop(default)]
    pub close: Prop<SharedString>,
    /// Shown. The popover opens and closes by itself; the app sets this to follow `toggle` and to close it after a choice in it.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PopoverVariant>,
    /// The content.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// What a [`Popover`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PopoverEvent {
    /// It opened (true) or closed: by its button, the close button, Escape or a press outside.
    #[args(open)]
    Toggle(bool),
}

/// The side of its trigger a popup stands on: it grows out of that side and goes back into it.
#[derive(Clone, Copy)]
pub(crate) struct Side(Signal<Placement>);

impl Side {
    pub(crate) fn new() -> Self {
        Self(signal(Placement::Bottom))
    }

    /// The popup was placed on `side`.
    pub(crate) fn set(self, side: Placement) {
        if self.0.get_untracked() != side {
            self.0.set(side);
        }
    }

    fn above(self) -> bool {
        self.0.get() == Placement::Top
    }

    /// The popup's look.
    pub(crate) fn popup(self, style: StyleRefinement) -> StyleRefinement {
        let style = popup(style);
        if self.above() { style.origin_bottom() } else { style }
    }

    /// Where the popup starts and ends: a step towards its trigger.
    pub(crate) fn away(self, style: StyleRefinement) -> StyleRefinement {
        let style = popup_away(style);
        if self.above() { style.translate_none().translate_y(space::S1) } else { style }
    }
}

/// A panel over the page, which stays usable; the keyboard focus goes into the panel as it opens and back to the button as it closes.
#[component]
pub fn Popover(props: PopoverProps, cx: Scope<PopoverEvent>) -> impl IntoElement {
    let open = signal(props.open.get_untracked());
    effect(move || {
        let next = props.open.get();
        untracked(|| open.set(next));
    });
    let (side, panel) = (Side::new(), element_ref());
    let set = move |next: bool| {
        open.set(next);
        cx.emit(PopoverEvent::Toggle(next));
    };
    let flush = move || props.variant.get() == PopoverVariant::Flush;
    let trigger = nsh_base::button()
        .accessibility_label(move || Some(props.trigger.get()))
        .self_start()
        .max_w(relative(1.0))
        .flex_row()
        .items_center()
        .gap(space::S2)
        .h(touch_height(height(Size::Default)))
        .px(space::S4);
    let trigger = face(trigger, || ButtonVariant::Outline)
        .style_when(move || open.get(), |s| s.bg(color::accent))
        .child(text(props.trigger).number_of_lines(1).flex_shrink(1.0))
        .child(turn(view(), open).child(icon().glyph(IconGlyph::ChevronDown).variant(IconVariant::Muted).size(Size::Small)));
    let closable = move || props.close.with(|c| says(c));
    let head = dynamic(move || {
        (!flush() && (closable() || props.title.with(|t| says(t)))).then(|| {
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(view().flex_1().child(when(move || props.title.with(|t| says(t)), move || typeset(text(props.title), text::LABEL).role(AccessibilityRole::Header))))
                .child(dynamic(move || {
                    let button = || icon_button().glyph(IconGlyph::Close).label(props.close).variant(IconButtonVariant::Ghost).size(Size::Small);
                    // Its glyph, not its edge, lines up with the content.
                    closable().then(|| button().my(-space::S1_5).mr(-space::S2).on_press(move || set(false)))
                }))
        })
    });
    nsh_base::popover()
        .max_w(relative(1.0))
        .open(move || Some(open.get()))
        .on_open_change(move |e: &nsh_base::PopoverEvent| {
            if let nsh_base::PopoverEvent::OpenChange(next, _) = e {
                set(*next);
            }
        })
        .on_open(move || {
            if is_desktop() {
                panel.focus();
            }
        })
        .on_position(move |e: &nsh_base::PopoverEvent| {
            if let nsh_base::PopoverEvent::Position(at, ..) = e {
                side.set(*at);
            }
        })
        .align(Align::Start)
        .offset(space::S1)
        .margin(space::S4)
        .popup_style(move |s| side.popup(s).w(space::S16 * 5.0).max_w(relative(1.0)))
        .popup_starting_style(move |s| side.away(s))
        .popup_ending_style(move |s| side.away(s))
        .trigger(trigger)
        .child(
            view()
                .element_ref(&panel)
                .focusable(true)
                .role(AccessibilityRole::Dialog)
                .label(move || either(props.title.get(), || props.trigger.get()))
                .style_when(move || !flush(), |s| s.p(space::S3).gap(space::S3))
                .child(head)
                .child(props.children),
        )
}
