//! 0074 Tag: a chip for a name, with a button that removes it.

use std::time::Duration;

use nsh_core::{EdgeInsets, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_min, live_slop},
    motion::{animate, duration, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        look::{dimmed, ringed, says},
        text::typeset,
    },
    tokens::{TypeStyle, color, motion, opacity, radius, size, space, stroke, text},
};

/// The look of a [`Tag`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TagVariant {
    /// A border over the page.
    #[default]
    Outline,
    /// Filled in the primary color.
    Primary,
    /// A quiet fill.
    Secondary,
}

/// The props of [`Tag`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TagProps {
    /// The name.
    pub label: Prop<SharedString>,
    /// What screen readers call the remove button, `{label}` the name; no button shows while it is empty or nothing handles the removal.
    #[prop(default)]
    pub remove: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TagVariant>,
    /// The height: 20, 24 or 32 pt; with a remove button it takes 44 pt of room on touch screens.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No removing.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Tag`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TagEvent {
    /// The remove button was pressed and the tag has faded away: the app drops it.
    Remove,
}

/// The height, the room at the ends and the type at `size`.
fn metrics(size: Size) -> (Points, Points, TypeStyle) {
    let caption = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };
    match size {
        Size::Small => (space::S5, space::S1_5, caption),
        Size::Default => (space::S6, space::S2, caption),
        Size::Large => (space::S8, space::S2_5, text::LABEL),
    }
}

/// The fill, border and text colors of `variant`.
fn colors(variant: TagVariant) -> (AdaptiveColor, AdaptiveColor, AdaptiveColor) {
    let clear = AdaptiveColor::TRANSPARENT;
    match variant {
        TagVariant::Outline => (clear, color::border(), color::foreground()),
        TagVariant::Primary => (color::primary(), clear, color::primary_foreground()),
        TagVariant::Secondary => (color::secondary(), clear, color::secondary_foreground()),
    }
}

/// The color of the remove button's glyph on `variant` at rest.
fn quiet(variant: TagVariant) -> AdaptiveColor {
    if variant == TagVariant::Primary { color::primary_foreground() } else { color::muted_foreground() }
}

/// How small a tag is as it goes.
const AWAY: f32 = 0.95;

/// A chip whose label shortens where there is little room; its remove button (Return or Space) fades it away, then reports.
#[component]
pub fn Tag(props: TagProps, cx: Scope<TagEvent>) -> impl IntoElement {
    let (variant, size, disabled) = (props.variant, props.size, props.disabled);
    let name = computed(move || SharedString::from(props.remove.with(|r| r.replace("{label}", &props.label.get()))));
    let named = computed(move || name.with(|n| says(n)));
    let removable = move || named.get() && cx.has_listeners();
    let shown = animated_value(1.0);
    let leaving = stored(None::<Spawned<()>>);
    // Another name in its place is another tag, which nobody removed.
    effect(move || {
        props.label.with(|_| ());
        if let Some(removal) = leaving.replace(None) {
            removal.cancel();
        }
        shown.set(1.0);
    });
    let leave = move || {
        if leaving.with(|l| l.is_some()) {
            return;
        }
        animate(&shown, 0.0, motion::FAST, motion::IN);
        leaving.replace(Some(set_timeout(Duration::from_millis(untracked(duration(motion::FAST)) as u64), move || cx.emit(TagEvent::Remove))));
    };
    // Touches grow over the tag's own label, not over what stands after it.
    let reach = move || {
        let around = live_slop(disabled.get(), nsh_core::Size::new(size::ICON_SMALL, size::ICON_SMALL));
        EdgeInsets { left: around.left + around.right - around.right.min(space::S1), right: around.right.min(space::S1), ..around }
    };
    let remove = move || {
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(name.get()))
            .disabled(disabled)
            .on_press(leave)
            .hit_slop(reach)
            .size(size::ICON_SMALL)
            .items_center()
            .justify_center()
            .rounded(radius::SM)
            .text_color(move || quiet(variant.get()))
            .hover(move |s| s.bg(move || colors(variant.get()).2.opacity(opacity::TINT)).text_color(move || colors(variant.get()).2))
            .focus_visible(ringed)
            .child(icon().glyph(IconGlyph::Close).size(Size::Small))
    };
    // As wide as the button's touch target, which would else reach the tag before it.
    let least = move || if removable() { touch_min() } else { space::S0 };
    let chip = view()
        .flex_row()
        .items_center()
        .max_w(relative(1.0))
        .min_w(least)
        .justify_between()
        .gap(space::S1)
        .h(move || metrics(size.get()).0)
        .pl(move || metrics(size.get()).1)
        .pr(move || if removable() { space::S1 } else { metrics(size.get()).1 })
        .rounded(radius::MD)
        .border(stroke::BORDER)
        .bg(move || colors(variant.get()).0)
        .border_color(move || colors(variant.get()).1)
        .text_color(move || colors(variant.get()).2)
        .bind_opacity(&shown)
        .bind_transform(TransformKind::Scale, &shown.interpolate(&[0.0, 1.0], &[AWAY, 1.0]))
        .child(dynamic(move || typeset(text(props.label).number_of_lines(1), metrics(size.get()).2).flex_shrink(1.0)))
        .child(dynamic(move || removable().then(remove)));
    // Hugs its name in a column and keeps to the middle of a row; as high as its touch target, so that those of wrapped rows stay apart.
    view()
        .items_start()
        .justify_center()
        .flex_shrink(1.0)
        .min_w(least)
        .min_h(move || if removable() && !is_desktop() { Length::from(size::TOUCH_MIN) } else { Length::Auto })
        .style_when(move || disabled.get(), dimmed)
        .child(chip)
}
