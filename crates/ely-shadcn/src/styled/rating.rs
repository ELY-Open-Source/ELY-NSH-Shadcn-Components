//! 0054 Rating: a row of stars, or bars that rise, filled up to the chosen one.

use nsh_core::{SvgPaint, TransformKind, canvas::LineJoin, prelude::*};

use crate::{
    Size,
    adaptive::touch_min,
    motion::{spring, state_transition},
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        icon_paths::outline,
        look::{dimmed, ringed},
        text::typeset,
        text_field::caption,
    },
    tokens::{color, icon, motion, radius, size, space, stroke, text},
};

/// The look of a [`Rating`]; `stars` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum RatingVariant {
    /// Stars.
    #[default]
    Stars,
    /// Bars, each taller than the one before: a priority or a strength.
    Bars,
}

/// The props of [`Rating`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RatingProps {
    /// The label above the row; screen readers name the group by it.
    pub label: Prop<SharedString>,
    /// How many are filled, 0 for none; the rating keeps what was chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// How many there are.
    #[prop(default = 5)]
    pub total: Prop<u32>,
    /// What screen readers call each: `{n}` is its number, `{total}` the count.
    #[prop(default)]
    pub step: Prop<SharedString>,
    /// The readout after the row: `{n}` filled of `{total}`; empty shows none.
    #[prop(default)]
    pub format: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<RatingVariant>,
    /// The side of a star: 16, 20 or 24 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Rating`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RatingEvent {
    /// Another one was chosen: how many are filled.
    Change(u32),
}

/// A solid star of `side` in the text color.
fn star(side: impl Fn() -> Points + Copy + 'static) -> impl IntoElement {
    canvas(move || {
        let scale = side().0 / icon::PATH_GRID;
        let (path, _) = outline(IconGlyph::Star);
        Painter::new()
            .scale(scale, scale)
            .line_width(icon::STROKE)
            .line_join(LineJoin::Round)
            .stroke_style_from_view(SvgPaint::CurrentColor)
            .fill_style_from_view(SvgPaint::CurrentColor)
            .fill_svg(path)
            .stroke_svg(path)
    })
    .size(side)
}

/// A press or the arrow keys choose one; under a pointer the row previews the choice, each mark springing in as it fills.
#[component]
pub fn Rating(props: RatingProps, cx: Scope<RatingEvent>) -> impl IntoElement {
    let disabled = props.disabled;
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let aimed = signal(None::<u32>);
    let shown = move || aimed.get().filter(|_| !disabled.get()).unwrap_or_else(|| chosen.get());
    let bars = move || props.variant.get() == RatingVariant::Bars;
    let side = move || match props.size.get() {
        Size::Small => size::ICON_SMALL,
        Size::Default => icon::DEFAULT,
        Size::Large => size::ICON,
    };
    let wide = move || if !bars() { side() } else if touch_min().0 > 0.0 { touch_min() - space::S2 } else { space::S1_5 };
    // Pulls the row back by the room around its first mark, `S2` at most, to stand the mark under the label's edge.
    let pull = move || {
        let room = ((wide() + (space::S0_5 + stroke::BORDER) * 2.0).max(touch_min()) - wide()) / 2.0;
        -room.min(space::S2)
    };
    let count = |words: SharedString, n: u32, total: u32| SharedString::from(words.replace("{n}", &n.to_string()).replace("{total}", &total.to_string()));
    let mark = move |index: ReadSignal<usize>, _: ReadSignal<usize>| {
        let n = move || index.get() as u32 + 1;
        let lit = move || n() <= shown();
        let fill = animated_value(if untracked(lit) { 1.0 } else { 0.0 });
        effect(move || spring(&fill, if lit() { 1.0 } else { 0.0 }, motion::SNAP));
        let high = move || side() * (n() as f32 / props.total.get().max(1) as f32);
        let bar = move |tone: fn() -> AdaptiveColor| view().absolute().bottom(space::S0).w(wide).h(high).rounded(radius::SM).bg(tone);
        let face = dynamic(move || {
            if bars() {
                view().w(wide).h(side).child(bar(color::input)).child(bar(color::primary).origin_bottom().bind_transform(TransformKind::ScaleY, &fill))
            } else {
                view()
                    .size(side)
                    .child(icon().glyph(IconGlyph::Star).variant(IconVariant::Muted).size(props.size))
                    .child(view().absolute().text_color(color::primary).bind_opacity(&fill).bind_transform(TransformKind::Scale, &fill).child(star(side)))
            }
        });
        let button = nsh_base::radio()
            .checked(move || chosen.get() == n())
            .disabled(disabled)
            .accessibility_label(move || Some(count(props.step.get(), n(), props.total.get())))
            .on_change(move |_: &bool| {
                aimed.set(None);
                chosen.set(n());
                cx.emit(RatingEvent::Change(n()));
            })
            .on_mouse_enter(move |_: &MouseEvent| aimed.set(Some(index.get_untracked() as u32 + 1)))
            .min_w(touch_min())
            .min_h(touch_min())
            .items_center()
            .justify_center()
            .p(space::S0_5)
            .rounded(radius::SM)
            .border(stroke::BORDER)
            .border_color(AdaptiveColor::TRANSPARENT)
            .focus_visible(ringed)
            .child(face);
        state_transition(button)
    };
    view().gap(space::S2).child(caption(text(props.label).number_of_lines(1))).child(
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .style_when(move || disabled.get(), dimmed)
            .child(
                nsh_base::radio_group()
                    .accessibility_label(move || Some(props.label.get()))
                    .on_mouse_leave(move |_: &MouseEvent| aimed.set(None))
                    .flex_row()
                    .ml(pull)
                    .child(each(move || (0..props.total.get() as usize).collect::<Vec<_>>(), |i: &usize| *i, mark)),
            )
            .child(dynamic(move || {
                (!props.format.with(|f| f.is_empty())).then(|| {
                    typeset(text(move || count(props.format.get(), shown(), props.total.get())).number_of_lines(1), text::BODY).tabular_nums().accessibility_elements_hidden(true).text_color(color::muted_foreground)
                })
            })),
    )
}
