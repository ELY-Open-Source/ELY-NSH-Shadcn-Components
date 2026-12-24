//! 0084 Indicator: a button with a count or a dot on its corner for what waits behind it.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_min, touch_slop},
    motion::{animate, spring},
    styled::{
        badge::badge,
        button::{ButtonVariant, face, height},
        look::says,
    },
    tokens::{color, motion, radius, size, space, stroke},
};

/// The look of an [`Indicator`]'s mark; `count` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum IndicatorVariant {
    /// The count on a badge.
    #[default]
    Count,
    /// A dot; only screen readers hear the count.
    Dot,
}

/// The props of [`Indicator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IndicatorProps {
    /// The button's label.
    pub label: Prop<SharedString>,
    /// The count; 0 shows no mark.
    #[prop(default)]
    pub count: Prop<u32>,
    /// The highest count the badge spells out; above it stand this number and a plus.
    #[prop(default = 99)]
    pub max: Prop<u32>,
    /// What screen readers say after the label, `{n}` the count; empty says the count itself, and nothing at 0.
    #[prop(default)]
    pub announce: Prop<SharedString>,
    /// The mark's look.
    #[prop(default)]
    pub variant: Prop<IndicatorVariant>,
    /// The button's height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What an [`Indicator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IndicatorEvent {
    /// The button was pressed.
    Press,
}

/// How small the mark is as its count changes.
const POP: f32 = 0.6;

/// A button and its mark, which springs up again with each new count.
#[component]
pub fn Indicator(props: IndicatorProps, cx: Scope<IndicatorEvent>) -> impl IntoElement {
    let (count, size) = (props.count, props.size);
    let first = count.get_untracked();
    let pop = animated_value(if first > 0 { 1.0 } else { 0.0 });
    // The last count above 0: the mark keeps it while it goes.
    let last = signal(first);
    let before = stored(first);
    effect(move || {
        let n = count.get();
        if before.replace(n) == n {
            return;
        }
        if n == 0 {
            animate(&pop, 0.0, motion::FAST, motion::IN);
        } else {
            last.set(n);
            pop.set(POP);
            spring(&pop, 1.0, motion::SNAP);
        }
    });
    let shown = move || {
        let (n, most) = (last.get(), props.max.get());
        SharedString::from(if n > most { format!("{most}+") } else { n.to_string() })
    };
    let counted = computed(move || last.get() > 0);
    let mark = move || match props.variant.get() {
        IndicatorVariant::Count => view().rounded(radius::FULL).child(badge().label(Prop::bind(shown)).size(Size::Small)),
        IndicatorVariant::Dot => view().size(space::S2).rounded(radius::FULL).bg(color::primary),
    }
    .ring(stroke::LINE)
    .ring_color(color::background);
    let mark = dynamic(move || counted.get().then(mark));
    let news = move || match props.announce.get() {
        words if says(&words) => words.replace("{n}", &count.get().to_string()),
        _ if count.get() > 0 => count.get().to_string(),
        _ => String::new(),
    };
    let said = move || SharedString::from(format!("{} {}", props.label.get(), news()).trim().to_string());
    let button = nsh_base::button()
        .accessibility_label(move || Some(said()))
        .on_press(move || cx.emit(IndicatorEvent::Press))
        .hit_slop(move || touch_slop(nsh_core::Size::new(size::TOUCH_MIN, height(size.get()))))
        .min_w(touch_min())
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .relative()
        .items_center()
        .justify_center()
        .h(move || height(size.get()))
        .px(move || if size.get() == Size::Small { space::S3 } else { space::S4 });
    face(button, || ButtonVariant::Outline).style_when(move || !props.label.with(|l| says(l)), |s| s.hidden()).child(text(props.label).number_of_lines(1).max_w(relative(1.0))).child(
        // No size of its own, so that the mark stands around the corner however wide it is.
        view()
            .absolute()
            .top(space::S0)
            .right(space::S0)
            .size(space::S0)
            .items_center()
            .justify_center()
            .accessibility_elements_hidden(true)
            .child(view().flex_shrink(0.0).bind_opacity(&pop).bind_transform(TransformKind::Scale, &pop).child(mark)),
    )
}
