//! 0264 FindReplace: a find and replace bar over a text; matches light in the text, the bar counts them and steps through them (reference image 9 db.query console, image 3 TEXTFIELD).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, IconButtonVariant, IconGlyph, Size, button,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::icon,
        icon_button::icon_button,
        text::typeset,
        text_field::shake,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The bar of a [`FindReplace`] at first; `find` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FindReplaceVariant {
    /// The find row; the chevron opens the replace row.
    #[default]
    Find,
    /// The find and replace rows open.
    Replace,
}

/// The props of [`FindReplace`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FindReplaceProps {
    /// What screen readers call the text.
    pub label: Prop<SharedString>,
    /// The text searched; it keeps its edits and replacements until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The words, in order: find field, replace field, match count (`{n}`, `{total}`), no matches, previous, next, replace, replace all, match case, whole word, pattern, close.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The bar at first.
    #[prop(default)]
    pub variant: Prop<FindReplaceVariant>,
    /// The text height: 12, 8 or 20 rows.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`FindReplace`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FindReplaceEvent {
    /// The text changed: the whole new text.
    Change(String),
    /// The close key was pressed.
    Close,
}

/// The text rows at `size`.
fn rows(size: Size) -> u32 {
    match size {
        Size::Small => 8,
        Size::Default => 12,
        Size::Large => 20,
    }
}

/// Find and replace over a text: the count flips up as the current match moves, the find box shakes vermilion when nothing matches, and the replace row folds open under the chevron.
#[component]
pub fn FindReplace(props: FindReplaceProps, cx: Scope<FindReplaceEvent>) -> impl IntoElement {
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let source = signal(props.value.get_untracked().to_string());
    effect(move || source.set(props.value.get().to_string()));
    let (query, replacement) = (signal(String::new()), signal(String::new()));
    let flags = signal([false; 3]);
    let found = signal((0u32, None::<u32>, false));
    let open = signal(None::<bool>);
    let replacing = move || open.get().unwrap_or(props.variant.get() == FindReplaceVariant::Replace);
    let target = component_ref::<nsh_base::Editor>();
    let api = move |f: &dyn Fn(&nsh_base::EditorApi)| match target.api::<nsh_base::EditorApi>() {
        Some(api) => f(&api),
        None => log::error!(target: "ely::find", "the bar acted before its text mounted"),
    };
    let offset = animated_value(0.0);
    let flip = animated_value(0.0);
    effect(move || {
        let (_, current, _) = found.get();
        if current.is_some() && !reduce_motion() {
            flip.keyframes([Keyframe::new(space::S2.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::FAST).easing(motion::OUT));
        }
    });
    let none = move || query.with(|q| !q.is_empty()) && found.get().0 == 0;
    effect(move || {
        if none() {
            shake(&offset);
        }
    });
    let fold = animated_value(if replacing() { 1.0 } else { 0.0 });
    effect(move || animate(&fold, if replacing() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let search = move || {
        let mut s = nsh_base::EditorSearch::new(query.get());
        let [case, whole, regex] = flags.get();
        s.case_sensitive = case;
        s.whole_word = whole;
        s.regex = regex;
        Some(s)
    };
    let field = move |at: usize, value: Signal<String>, first: bool| {
        view()
            .flex_1()
            .min_w(space::S0)
            .flex_row()
            .items_center()
            .h(touch_height(size::CONTROL))
            .px(space::S2)
            .rounded(radius::MICRO)
            .border(stroke::BORDER)
            .bg(color::card)
            .border_color(move || if first && none() { color::destructive() } else { color::input() })
            .focus_within(|s| s.border_color(color::ring))
            .style_when(move || first, |s| s.gap(space::S1))
            .bind_transform(TransformKind::TranslateX, &if first { offset } else { animated_value(0.0) })
            .child(
                nsh_base::input()
                    .value(value)
                    .label(move || word(at))
                    .placeholder(move || word(at).to_string())
                    .auto_focus(first)
                    .submit_behavior(SubmitBehavior::Submit)
                    .on_change(move |t: &str| value.set(t.to_string()))
                    .on_submit(move |_: &str| {
                        if first {
                            api(&|a| a.run(nsh_base::EditorCommand::FindNext));
                        } else {
                            api(&|a| a.replace(replacement.get_untracked()));
                        }
                    })
                    .on_key_press(move |key: &str| {
                        if key == "Escape" {
                            cx.emit(FindReplaceEvent::Close);
                        }
                    })
                    .flex_1()
                    .min_w(space::S0)
                    .h_full()
                    .font_family(text::INPUT.font)
                    .text_size(text::INPUT.size)
                    .text_color(color::card_foreground)
                    .placeholder_color(move || nsh_core::prelude::color(color::muted_foreground()))
                    .caret_color(move || nsh_core::prelude::color(color::ring())),
            )
    };
    let flag = move |at: usize, glyph: IconGlyph| {
        let on = move || flags.get()[at];
        state_transition(
            nsh_base::toggle()
                .accessibility_label(move || Some(word(8 + at)))
                .pressed(on)
                .on_change(move |_: &bool| flags.update(|f| f[at] = !f[at]))
                .size(touch_height(size::CONTROL_SMALL))
                .items_center()
                .justify_center()
                .rounded(radius::KEY)
                .border(stroke::HAIRLINE)
                .border_color(move || if on() { color::accent() } else { AdaptiveColor::TRANSPARENT })
                .bg(move || if on() { color::muted() } else { AdaptiveColor::TRANSPARENT })
                .text_color(move || if on() { color::accent() } else { color::muted_foreground() })
                .focus(|s| s.bg(color::ring))
                .child(icon().glyph(glyph).size(Size::Small)),
        )
    };
    let count = move || {
        typeset(
            text(move || {
                let (total, current, _) = found.get();
                if none() {
                    word(3).to_string()
                } else if query.with(String::is_empty) {
                    String::new()
                } else {
                    word(2).replace("{n}", &current.map_or(0, |c| c + 1).to_string()).replace("{total}", &total.to_string())
                }
            }),
            text::LABEL,
        )
        .min_w(space::S9)
        .text_right()
        .text_color(move || if none() { color::destructive() } else { color::foreground() })
        .bind_transform(TransformKind::TranslateY, &flip)
    };
    let step = move |glyph: IconGlyph, at: usize, command: nsh_base::EditorCommand| {
        icon_button().glyph(glyph).label(move || word(at)).variant(IconButtonVariant::Quiet).size(Size::Small).disabled(Prop::bind(move || found.get().0 == 0)).on_press(move || api(&|a| a.run(command)))
    };
    let find_row = view()
        .flex_row()
        .items_center()
        .gap(space::S1)
        .child(
            state_transition(
                nsh_base::toggle()
                    .accessibility_label(move || Some(word(6)))
                    .pressed(replacing)
                    .on_change(move |next: &bool| open.set(Some(*next)))
                    .size(touch_height(size::CONTROL_SMALL))
                    .items_center()
                    .justify_center()
                    .rounded(radius::KEY)
                    .focus(|s| s.bg(color::ring))
                    .child(view().bind_transform(TransformKind::Rotate, &fold.interpolate(&[0.0, 1.0], &[-90.0, 0.0])).child(icon().glyph(IconGlyph::ChevronDown).size(Size::Small))),
            ),
        )
        .child(field(0, query, true).child(flag(0, IconGlyph::Case)).child(flag(1, IconGlyph::Word)).child(flag(2, IconGlyph::Regex)))
        .child(count())
        .child(step(IconGlyph::ChevronUp, 4, nsh_base::EditorCommand::FindPrevious))
        .child(step(IconGlyph::ChevronDown, 5, nsh_base::EditorCommand::FindNext))
        .child(icon_button().glyph(IconGlyph::Close).label(move || word(11)).variant(IconButtonVariant::Close).size(Size::Small).on_press(move || cx.emit(FindReplaceEvent::Close)));
    let replace_row = move || {
        let drop = animated_value(if reduce_motion() { 0.0 } else { -space::S3.0 });
        animate(&drop, 0.0, motion::BASE, motion::OUT);
        view()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(space::S1)
            .pl(touch_height(size::CONTROL_SMALL) + space::S1)
            .bind_transform(TransformKind::TranslateY, &drop)
            .child(field(1, replacement, false))
            .child(button().label(move || word(6)).variant(ButtonVariant::Outline).size(Size::Small).disabled(Prop::bind(move || found.get().0 == 0)).on_press(move || api(&|a| a.replace(replacement.get_untracked()))))
            .child(
                button().label(move || word(7)).variant(ButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || found.get().0 == 0)).on_press(move || {
                    api(&|a| {
                        let done = a.replace_all(replacement.get_untracked());
                        log::info!(target: "ely::find", "replaced {} matches", done.count);
                    })
                }),
            )
    };
    view()
        .w_full()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .overflow_hidden()
        .child(
            view()
                .gap(space::S1)
                .p(space::S2)
                .bg(color::background)
                .border_b(stroke::BORDER)
                .border_color(color::foreground)
                .accessible(true)
                .role(AccessibilityRole::Search)
                .label(move || word(0))
                .child(find_row)
                .child(when(replacing, replace_row)),
        )
        .child(
            nsh_base::editor()
                .component_ref(&target)
                .value(move || Some(SharedString::from(source.get())))
                .accessibility_label(move || Some(props.label.get()))
                .font_family(Some(SharedString::from(text::INPUT.font)))
                .font_size(text::BODY.size)
                .line_height(text::BODY.line_height + space::S1)
                .soft_wrap(true)
                .min_rows(move || Some(rows(props.size.get())))
                .max_rows(move || Some(rows(props.size.get())))
                .search(search)
                .on_search_change(move |r: &nsh_base::EditorSearchResult| found.set((r.count, r.current, r.error.is_some())))
                .on_change(move |value: &SharedString| {
                    source.set(value.to_string());
                    cx.emit(FindReplaceEvent::Change(value.to_string()));
                })
                .w_full()
                .bg(color::card),
        )
}
