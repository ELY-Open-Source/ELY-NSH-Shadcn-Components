//! 0163 NavBar: the top bar of an app: its name, its sections and its search; sections that do not fit fold into a menu.

use nsh_core::{TransformKind, element::linked_signal, prelude::*};

use crate::{
    Size,
    adaptive::touch_min,
    motion::{spring, state_transition},
    styled::{
        button::height,
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        look::{named, popup_away, ringed, says, scrim_style, told},
        menu::{DROP, choice, rows, surface},
        text::{measure, typeset},
        toolbar::apart,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`NavBar`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum NavBarVariant {
    /// The current section shaded.
    #[default]
    Default,
    /// The current section underlined on the bar's lower edge.
    Line,
}

/// The props of [`NavBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavBarProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The app's name.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The sections.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The index of the section the user is in.
    #[prop(default)]
    pub current: Prop<u32>,
    /// What screen readers call the button of the menu the sections fold into; without it that button is left out.
    #[prop(default)]
    pub menu: Prop<SharedString>,
    /// What screen readers call the search button; empty shows none.
    #[prop(default)]
    pub search: Prop<SharedString>,
    /// What screen readers call the back button; empty shows none.
    #[prop(default)]
    pub back: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<NavBarVariant>,
}

/// What a [`NavBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NavBarEvent {
    /// A section was chosen: its index.
    #[args(index)]
    Navigate(u32),
    /// The back button was pressed.
    Back,
    /// The search button was pressed.
    Search,
}

/// The bar's height: 56 pt.
const HEIGHT: f32 = space::S12.0 + space::S2.0;

/// How much narrower than it asks for a box may be laid out: layout rounds to device pixels.
const ROUNDING: f32 = 1.0;

/// A line of no height, `width` long where the window and the box around it have room: a parent that hugs the box stays as wide while its content folds.
pub(crate) fn strut(width: impl Fn() -> f32 + 'static) -> View {
    view().h(space::S0).w(move || px(width()).min(window().width)).max_w(relative(1.0))
}

/// Whether content `need` wide fits a box measured `wide`; one pushed past the window by its own content has only the window's room.
pub(crate) fn fits(need: f32, wide: Signal<f32>) -> bool {
    need <= wide.get().min(window().width.0) + ROUNDING
}

/// A mark that springs to the current item of a row or a column and stretches to its length.
#[derive(Clone, Copy)]
pub(crate) struct Glide {
    frames: Signal<Vec<(f32, f32)>>,
    length: Memo<f32>,
    shift: AnimatedValue,
    stretch: AnimatedValue,
}

impl Glide {
    /// A mark on the item `at` says, on none while that is `None`.
    pub(crate) fn new(at: impl Fn() -> Option<usize> + 'static) -> Self {
        let frames = signal(Vec::<(f32, f32)>::new());
        let span = computed(move || at().and_then(|at| frames.with(|f| f.get(at).copied())).unwrap_or_default());
        let (shift, stretch, before) = (animated_value(0.0), animated_value(1.0), stored(0.0_f32));
        effect(move || {
            let (start, length) = span.get();
            let was = before.replace(length);
            if was > 0.0 && length > 0.0 {
                stretch.set(was / length);
                spring(&shift, start, motion::SNAP);
                spring(&stretch, 1.0, motion::SNAP);
            } else {
                shift.set(start);
                stretch.set(1.0);
            }
        });
        Self { frames, length: computed(move || span.get().1), shift, stretch }
    }

    /// Notes where item `at` starts and how long it is.
    pub(crate) fn note(self, at: usize, start: Points, length: Points) {
        self.frames.update(|f| {
            if f.len() <= at {
                f.resize(at + 1, (0.0, 0.0));
            }
            f[at] = (start.0, length.0);
        });
    }

    /// `mark` as the mark of a row.
    pub(crate) fn along(self, mark: View) -> View {
        let length = self.length;
        mark.absolute().left(space::S0).w(move || px(length.get())).origin_left().bind_transform(TransformKind::TranslateX, &self.shift).bind_transform(TransformKind::ScaleX, &self.stretch)
    }

    /// `mark` as the mark of a column.
    pub(crate) fn down(self, mark: View) -> View {
        let length = self.length;
        mark.absolute().top(space::S0).h(move || px(length.get())).origin_top().bind_transform(TransformKind::TranslateY, &self.shift).bind_transform(TransformKind::ScaleY, &self.stretch)
    }
}

/// A bar over the page; sections are links, and screen readers hear which one is the current page.
#[component]
pub fn NavBar(props: NavBarProps, cx: Scope<NavBarEvent>) -> impl IntoElement {
    let line = move || props.variant.get() == NavBarVariant::Line;
    let current = linked_signal(move || props.current.get() as usize);
    let shown = |words: Prop<SharedString>| move || words.with(|w| says(w));
    let listed = told(props.items);
    let wide = signal(f32::MAX);
    let gap = || apart(size::CONTROL_SMALL).max(space::S2);
    // What the bar needs to show every section.
    let need = computed(move || {
        let button = (height(Size::Small) + gap()).0;
        let sections: f32 = props.items.with(|t| t.iter().filter(|name| says(name)).map(|name| (measure(name, text::LABEL) + (space::S3 + stroke::BORDER).0 * 2.0).max(touch_min().0) + space::S1.0).sum());
        let buttons = [props.back, props.search].into_iter().filter(|words| shown(*words)()).count() as f32 * button;
        props.title.with(|t| if says(t) { measure(t, text::TITLE) } else { 0.0 }) + sections + buttons + (space::S4 * 4.0).0
    });
    let folded = computed(move || !listed.with(Vec::is_empty) && !fits(need.get(), wide));
    let go = move |i: usize| {
        current.set(i);
        cx.emit(NavBarEvent::Navigate(i as u32));
    };
    let name = move |i: usize| props.items.with(|t| t.get(i).cloned().unwrap_or_default());
    let every = move || listed.get();
    let sections = move || {
        let mark = Glide::new(move || Some(current.get()).filter(|at| listed.with(|s| s.contains(at))));
        let section = move |index: ReadSignal<usize>, _: ReadSignal<usize>| {
            let i = index.get_untracked();
            let on = move || current.get() == i;
            let pill = state_transition(view())
                .h(size::CONTROL_SMALL)
                .items_center()
                .justify_center()
                .px(space::S3)
                .rounded(radius::MD)
                .border(stroke::BORDER)
                .border_color(AdaptiveColor::TRANSPARENT)
                .bg(move || if on() && !line() { color::accent() } else { AdaptiveColor::TRANSPARENT })
                .text_color(move || if on() { color::foreground() } else { color::muted_foreground() })
                .group_hover(|s| s.bg(color::accent).text_color(color::foreground))
                .group_focus_visible(ringed)
                .child(
                    typeset(text(move || name(i)).number_of_lines(1), text::BODY)
                        .min_w(move || px(measure(&name(i), text::LABEL)))
                        .text_center()
                        .style_when(on, |s| s.font_weight(FontWeight(text::LABEL.weight))),
                );
            nsh_base::link()
                .current(on)
                .accessibility_label(move || Some(name(i)))
                .on_press(move || go(i))
                .on_layout(move |b: &Bounds<Points>| mark.note(i, b.origin.x, b.size.width))
                .group()
                .h_full()
                .min_w(touch_min())
                .justify_center()
                .child(pill)
        };
        view()
            .relative()
            .h_full()
            .flex_row()
            .gap(space::S1)
            .child(each(every, |i: &usize| *i, section))
            .child(dynamic(move || line().then(|| mark.along(view().bottom(-stroke::BORDER).h(stroke::LINE).bg(color::foreground)))))
    };
    let menu = move || {
        nsh_base::menu()
            .offset(DROP)
            .margin(space::S2)
            .popup_style(surface)
            .popup_starting_style(popup_away)
            .popup_ending_style(popup_away)
            .backdrop_style(scrim_style)
            .trigger(icon_button().glyph(IconGlyph::Menu).label(props.menu).variant(IconButtonVariant::Ghost).size(Size::Small))
            .child(rows().child(each(every, |i: &usize| *i, move |i, _| {
                let i = i.get_untracked();
                choice(move || name(i), move || current.get() == i, move || go(i))
            })))
    };
    let button = move |glyph: IconGlyph, words: Prop<SharedString>, event: NavBarEvent| {
        when(shown(words), move || {
            let event = event.clone();
            icon_button().glyph(glyph).label(words).variant(IconButtonVariant::Ghost).size(Size::Small).on_press(move || cx.emit(event.clone()))
        })
    };
    view()
        .role(AccessibilityRole::Navigation)
        .label(props.label)
        .w_full()
        .flex_shrink(1.0)
        .bg(color::background)
        .border_b(stroke::BORDER)
        .border_color(color::border)
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(strut(move || need.get()))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(gap)
                .h(px(HEIGHT))
                .px(space::S4)
                .child(button(IconGlyph::ArrowLeft, props.back, NavBarEvent::Back))
                .child(when(folded, move || named(move || props.menu.get(), menu)))
                .child(when(shown(props.title), move || typeset(text(props.title).number_of_lines(1), text::TITLE).flex_shrink(1.0).mr(space::S2).text_color(color::foreground)))
                .child(when(move || !folded.get(), sections))
                .child(view().flex_1())
                .child(button(IconGlyph::Search, props.search, NavBarEvent::Search)),
        )
}
