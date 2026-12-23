//! 0091 Logo: the library's mark, three bars that make an E without its stem, beside a wordmark.

use nsh_core::{SvgPaint, TransformKind, prelude::*};

use crate::{
    Size,
    styled::text::typeset,
    tokens::{TypeStyle, color, icon, motion, radius, size, space, text},
};

/// The look of a [`Logo`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LogoVariant {
    /// The mark, the wordmark and the tagline.
    #[default]
    Default,
    /// The mark alone.
    Mark,
    /// The mark on a tile in the primary color, as the head of a sidebar.
    Tile,
}

/// The props of [`Logo`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LogoProps {
    /// The wordmark; empty shows none.
    #[prop(default)]
    pub mark: Prop<SharedString>,
    /// The line under the wordmark; empty shows none.
    #[prop(default)]
    pub tagline: Prop<SharedString>,
    /// What screen readers hear.
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LogoVariant>,
    /// The mark's side: 20, 24 or 32 pt, the words in proportion.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The bars on the icon grid: the length and the top of each.
const BARS: [(f32, f32); 3] = [(16.0, 4.5), (10.0, 10.5), (16.0, 16.5)];

/// Where the bars start on the icon grid.
const LEFT: f32 = 4.0;

/// The thickness of a bar on the icon grid.
const WEIGHT: f32 = 3.0;

/// The radius of a bar's corners on the icon grid.
const CORNER: f32 = 1.0;

/// The side of the mark, the side of its tile and the type of the wordmark at `size`.
fn metrics(size: Size) -> (Points, Points, TypeStyle) {
    match size {
        Size::Small => (space::S5, size::CONTROL_SMALL, TypeStyle { weight: text::TITLE.weight, ..text::LABEL }),
        Size::Default => (space::S6, size::CONTROL_LARGE, text::TITLE),
        Size::Large => (space::S8, space::S12, text::H2),
    }
}

/// The three bars in the text color around them, `grown` their share of full length, each from its left end.
fn bars(side: Points, grown: &[AnimatedValue]) -> View {
    let unit = side.0 / icon::PATH_GRID;
    let bar = |(&(length, top), share): (&(f32, f32), &AnimatedValue)| {
        let area = Bounds::new(Point::default(), nsh_core::Size::new(px(length * unit), px(WEIGHT * unit)));
        canvas(Painter::new().fill_style_from_view(SvgPaint::CurrentColor).begin_path().round_rect(area, px(CORNER * unit)).fill())
            .absolute()
            .left(px(LEFT * unit))
            .top(px(top * unit))
            .w(area.size.width)
            .h(area.size.height)
            .origin_left()
            .bind_transform(TransformKind::ScaleX, share)
    };
    view().relative().size(side).flex_shrink_0().children(BARS.iter().zip(grown).map(bar).collect::<Vec<_>>())
}

/// A logo whose words narrow to the width given; the bars grow from the left once as it is made.
#[component]
pub fn Logo(props: LogoProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let grown: Vec<AnimatedValue> = BARS.iter().map(|_| animated_value(if reduce_motion() { 1.0 } else { 0.0 })).collect();
    if !reduce_motion() {
        for (i, share) in grown.iter().enumerate() {
            share.timing_with(1.0, Timing { delay_ms: motion::FAST / 2.0 * i as f32, ..Timing::new(motion::SLOW, motion::OUT) });
        }
    }
    let mark = dynamic(move || {
        let (side, tile, _) = metrics(size.get());
        match variant.get() {
            LogoVariant::Tile => view()
                .size(tile)
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .rounded(radius::LG)
                .bg(color::primary)
                .text_color(color::primary_foreground)
                .child(bars(side, &grown)),
            LogoVariant::Default | LogoVariant::Mark => bars(side, &grown),
        }
    });
    let words = move || {
        view()
            .flex_shrink(1.0)
            .min_w(space::S0)
            .child(dynamic(move || (!props.mark.with(|m| m.is_empty())).then(|| typeset(text(props.mark).number_of_lines(1), metrics(size.get()).2))))
            .child(dynamic(move || (!props.tagline.with(|t| t.is_empty())).then(|| typeset(text(props.tagline).number_of_lines(1), text::CAPTION).text_color(color::muted_foreground))))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(props.label)
        .self_start()
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .flex_row()
        .items_center()
        .gap(space::S2)
        .text_color(color::foreground)
        .child(mark)
        .child(when(move || variant.get() != LogoVariant::Mark && !(props.mark.with(|m| m.is_empty()) && props.tagline.with(|t| t.is_empty())), words))
}
