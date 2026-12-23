//! 0178 Spotlight: one large search over every kind of thing in the app, narrowed by category, the highlighted result previewed (reference image 9 db.query console, image 8 readout window).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size, ToggleButtonVariant, search_field, toggle_button,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`Spotlight`]; `preview` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SpotlightVariant {
    /// Results beside a preview of the highlighted one; stacked when narrow.
    #[default]
    Preview,
    /// Results only, each with its detail on a second line.
    List,
}

/// The props of [`Spotlight`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpotlightProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The search field's hint.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The categories.
    #[prop(default)]
    pub categories: Prop<Vec<SharedString>>,
    /// The results of each category.
    #[prop(default)]
    pub results: Prop<Vec<Vec<SharedString>>>,
    /// The detail of each result, in the shape of `results`.
    #[prop(default)]
    pub details: Prop<Vec<Vec<SharedString>>>,
    /// The keys line under the results.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// Shown when nothing matches; `{query}` is the search.
    #[prop(default)]
    pub empty: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SpotlightVariant>,
}

/// What a [`Spotlight`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SpotlightEvent {
    /// A result was opened: its category and its index in the category.
    #[args(category, result)]
    Open(u32, u32),
    /// Escape was pressed in an empty search.
    Close,
}

/// A spotlight search: the highlight band slides between results, the preview rises in with each new one.
#[component]
pub fn Spotlight(props: SpotlightProps, cx: Scope<SpotlightEvent>) -> impl IntoElement {
    let list = move || props.variant.get() == SpotlightVariant::List;
    let query = signal(String::new());
    let only = signal(None::<usize>);
    let hot = signal(0_usize);
    let fold = signal(false);
    let name = move |c: usize, i: usize| props.results.with(|r| r.get(c).and_then(|row| row.get(i)).cloned().unwrap_or_default());
    let detail = move |c: usize, i: usize| props.details.with(|r| r.get(c).and_then(|row| row.get(i)).cloned().unwrap_or_default());
    let found = move || {
        let q = query.get().to_lowercase();
        props.results.with(|r| {
            r.iter()
                .enumerate()
                .filter(|(c, _)| only.get().is_none_or(|o| o == *c))
                .flat_map(|(c, row)| row.iter().enumerate().filter(|(_, n)| n.to_lowercase().contains(&q)).map(move |(i, _)| (c, i)))
                .collect::<Vec<_>>()
        })
    };
    let open = move |(c, i): (usize, usize)| cx.emit(SpotlightEvent::Open(c as u32, i as u32));
    let typing = signal(false);
    effect(move || {
        if !typing.get() {
            return;
        }
        let keys = KeyOptions { when: When::Always, repeat: true, for_focus: true, ..KeyOptions::default() };
        on_key_with("down", keys.clone(), move |_| hot.update(|h| *h = (*h + 1).min(found().len().saturating_sub(1))));
        on_key_with("up", keys, move |_| hot.update(|h| *h = h.saturating_sub(1)));
        if query.with(String::is_empty) {
            on_key_with("escape", KeyOptions { when: When::Always, ..KeyOptions::default() }, move |_| cx.emit(SpotlightEvent::Close));
        }
    });
    let band = animated_value(0.0);
    effect(move || animate(&band, hot.get() as f32 * touch_height(size::CONTROL_LARGE).0, motion::FAST, motion::OUT));
    let chip = move |c: usize| {
        toggle_button()
            .label(Prop::bind(move || props.categories.with(|t| t.get(c).cloned().unwrap_or_default())))
            .pressed(move || only.get() == Some(c))
            .variant(ToggleButtonVariant::Accent)
            .size(Size::Small)
            .on_change(move |on: &bool| {
                only.set(on.then_some(c));
                hot.set(0);
            })
    };
    let row = move |at: usize, (c, i): (usize, usize)| {
        let here = move || hot.get() == at;
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(name(c, i)))
            .on_press(move || open((c, i)))
            .on_mouse_enter(move |_: &MouseEvent| hot.set(at))
            .flex_row()
            .items_center()
            .gap(space::S3)
            .h(touch_height(size::CONTROL_LARGE))
            .px(space::S3)
            .focus_visible(|s| s.bg(color::muted))
            .child(typeset(text(move || props.categories.with(|t| t.get(c).cloned().unwrap_or_default())), text::MICRO).uppercase().w(space::S9 * 1.5).text_color(color::muted_foreground))
            .child(
                view()
                    .flex_1()
                    .child(typeset(text(move || name(c, i)), text::LABEL).uppercase().number_of_lines(1).text_color(move || if here() { color::foreground() } else { color::muted_foreground() }))
                    .child(typeset(text(move || detail(c, i)), text::MICRO).number_of_lines(1).text_color(color::muted_foreground).style_when(move || !list(), |s| s.hidden())),
            )
    };
    let preview = move || {
        let pick = found().get(hot.get()).copied();
        let rise = animated_value(0.0);
        if !reduce_motion() {
            rise.keyframes([Keyframe::new(space::S3.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
        }
        view()
            .flex_1()
            .min_w(space::S9 * 4.0)
            .gap(space::S2)
            .p(space::S4)
            .bg(color::muted)
            .border_l(move || if fold.get() { space::S0 } else { stroke::HAIRLINE })
            .border_t(move || if fold.get() { stroke::HAIRLINE } else { space::S0 })
            .border_color(color::border)
            .style_when(move || list() || pick.is_none(), |s| s.hidden())
            .bind_transform(TransformKind::TranslateY, &rise)
            .children(pick.map(|(c, i)| {
                view()
                    .gap(space::S2)
                    .child(view().w(space::S4).h(stroke::BORDER).bg(color::accent))
                    .child(typeset(text(name(c, i)), text::TITLE).uppercase().text_color(color::foreground))
                    .child(typeset(text(detail(c, i)), text::BODY).text_color(color::muted_foreground))
            }))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Search)
        .label(props.label)
        .w_full()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .overflow_hidden()
        .on_layout(move |b: &Bounds<Points>| fold.set(b.size.width.0 < space::S9.0 * 10.0))
        .child(
            view()
                .gap(space::S2)
                .p(space::S3)
                .border_b(stroke::BORDER)
                .border_color(color::foreground)
                .child(search_field().label(props.label).placeholder(props.placeholder).value(move || SharedString::from(query.get())).size(Size::Large).on_change(move |t: &String| {
                    query.set(t.clone());
                    hot.set(0);
                })
                .on_focus(move |on: &bool| typing.set(*on))
                .on_submit(move |_: &String| {
                    if let Some(pick) = found().get(hot.get()).copied() {
                        open(pick);
                    }
                }))
                .child(dynamic(move || view().flex_row().flex_wrap().gap(space::S2).children((0..props.categories.with(Vec::len)).map(chip)))),
        )
        .child(dynamic(move || {
            let hits = found();
            if hits.is_empty() {
                return typeset(text(props.empty.with(|e| e.replace("{query}", &query.get()))), text::BODY).p(space::S4).text_color(color::muted_foreground).into_element();
            }
            view()
                .flex_row()
                .style_when(move || fold.get(), |s| s.flex_col())
                .child(
                    view()
                        .relative()
                        .flex_1()
                        .py(space::S1)
                        .child(view().absolute().top(space::S1).left(space::S0).right(space::S0).h(touch_height(size::CONTROL_LARGE)).bg(color::muted).border_l(stroke::FOCUS).border_color(color::accent).bind_transform(TransformKind::TranslateY, &band))
                        .children(hits.into_iter().enumerate().map(move |(at, pick)| row(at, pick))),
                )
                .child(dynamic(preview))
                .into_element()
        }))
        .child(typeset(text(props.hint), text::MICRO).px(space::S3).py(space::S2).border_t(stroke::HAIRLINE).border_color(color::border).text_color(color::muted_foreground))
}
