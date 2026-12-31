//! 0264 FindReplace: a text to edit under a find bar that marks every match, counts them, steps through them and replaces them.

use nsh_base::{EditorApi, EditorCommand, EditorStyles, text_view::PartStyle};
use nsh_core::{
    TransformKind,
    element::{LinkedSignal, linked_signal},
    keymap::When,
    prelude::*,
};

use crate::{
    Size,
    adaptive::touch_height,
    motion::animate,
    styled::{
        button::{ButtonVariant, button},
        code_editor::{LEAD, lead, numbered_styles, source},
        icon::{IconGlyph, icon},
        icon_button::{IconButtonVariant, icon_button},
        look::{either, named, says},
        rich_text_editor::{part, tool},
        text::{fill, typeset},
        text_field::{entry, field_box, field_height, shake},
        toolbar::apart,
    },
    tokens::{color, motion, opacity, radius, size, space, stroke, text},
};

/// What a [`FindReplace`] opens with; `find` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FindReplaceVariant {
    /// The find field alone; its chevron opens the replace field.
    #[default]
    Find,
    /// The find and replace fields.
    Replace,
}

/// The props of [`FindReplace`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FindReplaceProps {
    /// What screen readers call the text.
    pub label: Prop<SharedString>,
    /// The text to search; it keeps its edits and replacements until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// What to look for at first, such as the word selected elsewhere; the find field keeps what is typed until the app sets another.
    #[prop(default)]
    pub query: Prop<SharedString>,
    /// The words, in order: the find field, the replace field, the count with `{n}` and `{total}`, no matches, previous, next, replace, replace all, match case, whole words, regular expression, close, and the chevron.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// What it opens with.
    #[prop(default)]
    pub variant: Prop<FindReplaceVariant>,
    /// The height of the text: 12, 8 or 20 lines.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`FindReplace`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FindReplaceEvent {
    /// The text changed: the whole new text.
    Change(String),
    /// The close button or Escape in a field asked it to go.
    Close,
}

/// The switches of a search: their glyphs, and the place of their names in `labels`.
const FLAGS: [(IconGlyph, usize); 3] = [(IconGlyph::Case, 8), (IconGlyph::Word, 9), (IconGlyph::Regex, 10)];

/// A quarter turn in degrees: the chevron points at the closed replace field.
const QUARTER: f32 = 90.0;

/// The least width of a field before what stands beside it wraps under it.
const FIELD: Points = Points(space::S16.0 * 3.5);

/// The lines of text at `size`.
fn rows(size: Size) -> f32 {
    match size {
        Size::Small => 8.0,
        Size::Default => 12.0,
        Size::Large => 20.0,
    }
}

/// The text's parts: every match on a tint, the current one outlined too.
fn styles() -> EditorStyles {
    let mut styles = numbered_styles();
    let mark = || part(|s| s.rounded(radius::SM).bg(|| color::foreground().opacity(opacity::TINT)));
    styles.search_match = Some(PartStyle(mark()));
    styles.current_search_match = Some(PartStyle(part(|s| s.border(stroke::BORDER).border_color(color::primary))));
    styles
}

/// Return in the find field goes to the next match, in the replace field replaces the current one; the find box shakes once as nothing matches.
#[component]
pub fn FindReplace(props: FindReplaceProps, cx: Scope<FindReplaceEvent>) -> impl IntoElement {
    let word = move |at: usize| props.labels.with(|l| l.get(at).filter(|w| says(w)).cloned().unwrap_or_default());
    let typed = linked_signal(move || props.value.get());
    let (query, with) = (linked_signal(move || props.query.get().to_string()), linked_signal(String::new));
    let flags = signal([false; 3]);
    let found = signal((0_u32, None::<u32>));
    let open = linked_signal(move || props.variant.get() == FindReplaceVariant::Replace);
    let target = component_ref::<nsh_base::Editor>();
    let act = move |run: &dyn Fn(&EditorApi)| match target.api::<EditorApi>() {
        Some(api) => run(&api),
        None => log::error!(target: "ely::find", "the bar acted before its text mounted"),
    };
    let (none, idle) = (computed(move || !query.with(String::is_empty) && found.get().0 == 0), move || found.get().0 == 0);
    let offset = animated_value(0.0);
    effect(move || {
        if none.get() {
            shake(&offset);
        }
    });
    let search = move || {
        let mut search = nsh_base::EditorSearch::new(query.get());
        [search.case_sensitive, search.whole_word, search.regex] = flags.get();
        Some(search)
    };
    let field = move |name: usize, value: LinkedSignal<String>, wrong: Prop<bool>, enter: fn(&EditorApi, String)| {
        let editing = signal(false);
        effect(move || {
            if editing.get() {
                on_key_with("escape", KeyOptions { when: When::Always, for_focus: true, ..KeyOptions::default() }, move |_| cx.emit(FindReplaceEvent::Close));
            }
        });
        let input = nsh_base::input()
            .value(move || value.get())
            .label(move || either(word(name), || props.label.get()))
            .placeholder(move || word(name).to_string())
            .role(if name == 0 { AccessibilityRole::Search } else { AccessibilityRole::Textbox })
            .auto_focus(name == 0)
            .auto_capitalize(AutoCapitalize::None)
            .auto_correct(false)
            .submit_behavior(SubmitBehavior::Submit)
            .on_change(move |t: &str| value.set(t.to_string()))
            .on_focus(move || editing.set(true))
            .on_blur(move || editing.set(false))
            .on_submit(move |_: &str| act(&|api| enter(api, with.get_untracked())));
        field_box(view(), Prop::from(Size::Small), wrong, Prop::from(false))
            .flex_1()
            .min_w(FIELD)
            .h(touch_height(field_height(Size::Small)))
            .child(entry(input, Prop::from(Size::Small), wrong, Prop::from(false)))
    };
    let switches = view().flex_row().gap(space::S0_5).mr(-space::S1_5).children(FLAGS.iter().enumerate().map(|(i, &(glyph, name))| {
        named(move || word(name), move || {
            tool(move || flags.get()[i])
                .size(touch_height(space::S6))
                .accessibility_label(move || Some(word(name)))
                .on_change(move |on: &bool| flags.update(|f| f[i] = *on))
                .child(icon().glyph(glyph).size(Size::Small))
        })
    }));
    let count = move || {
        let (total, at) = found.get();
        match (query.with(String::is_empty), total) {
            (true, _) => SharedString::default(),
            (_, 0) => word(3),
            _ => fill(&word(2), &[("n", &at.map_or(0, |i| i + 1).to_string()), ("total", &total.to_string())]),
        }
    };
    let step = move |glyph: IconGlyph, name: usize, command: EditorCommand| {
        named(move || word(name), move || icon_button().glyph(glyph).label(move || word(name)).variant(IconButtonVariant::Ghost).size(Size::Small).disabled(idle).on_press(move || act(&|api| api.run(command))))
    };
    let beside = view()
        .flex_row()
        .items_center()
        .gap(apart(size::CONTROL_SMALL))
        .child(view().min_w(space::S16).flex_1().px(space::S1).child(named(count, move || typeset(text(count).number_of_lines(1), text::CAPTION).tabular_nums().text_color(move || if none.get() { color::destructive() } else { color::muted_foreground() }))))
        .child(step(IconGlyph::ChevronUp, 4, EditorCommand::FindPrevious))
        .child(step(IconGlyph::ChevronDown, 5, EditorCommand::FindNext))
        .child(named(move || word(11), move || icon_button().label(move || word(11)).variant(IconButtonVariant::Close).size(Size::Small).on_press(move || cx.emit(FindReplaceEvent::Close))));
    let angle = animated_value(if open.get_untracked() { 0.0 } else { -QUARTER });
    effect(move || animate(&angle, if open.get() { 0.0 } else { -QUARTER }, motion::BASE, motion::OUT));
    let turns = move || if word(12).is_empty() { word(6) } else { word(12) };
    let chevron = move || tool(move || false)
        .pressed(move || open.get())
        .accessibility_label(move || Some(turns()))
        .on_change(move |next: &bool| open.set(*next))
        .child(view().bind_transform(TransformKind::Rotate, &angle).child(icon().glyph(IconGlyph::ChevronDown).size(Size::Small)));
    let row = || view().flex_1().flex_row().flex_wrap().items_center().gap_x(space::S1).gap_y(apart(size::CONTROL_SMALL));
    let finding = view().flex_row().gap(space::S1).child(named(turns, chevron)).child(
        row()
            .child(field(0, query, Prop::bind(move || none.get()), |api, _| api.run(EditorCommand::FindNext)).bind_transform(TransformKind::TranslateX, &offset).child(switches))
            .child(beside),
    );
    let replacing = move || {
        let shown = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
        animate(&shown, 1.0, motion::BASE, motion::OUT);
        let replace = |name: usize, run: fn(&EditorApi, String)| named(move || word(name), move || button().label(move || word(name)).variant(ButtonVariant::Outline).size(Size::Small).disabled(idle).on_press(move || act(&|api| run(api, with.get_untracked()))));
        row()
            .pl(touch_height(size::CONTROL_SMALL) + space::S1)
            .bind_opacity(&shown)
            .child(field(1, with, Prop::from(false), |api, with| _ = api.replace(with)))
            .child(replace(6, |api, with| _ = api.replace(with)))
            .child(replace(7, |api, with| _ = api.replace_all(with)))
    };
    let bar = view()
        .gap(apart(size::CONTROL_SMALL))
        .p(space::S2)
        .border_b(stroke::BORDER)
        .border_color(color::border)
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(move || either(word(0), || props.label.get()))
        .child(finding)
        .child(when(move || open.get(), replacing));
    let body = source(signal(false))
        .component_ref(&target)
        .value(move || Some(typed.get()))
        .accessibility_label(move || Some(props.label.get()))
        .folding(false)
        .gutter_decorations_width(LEAD)
        .decorations(lead())
        .styles(styles())
        .search(search)
        .on_search_change(move |r: &nsh_base::EditorSearchResult| found.set((r.count, r.current)))
        .on_change(move |change: &nsh_base::EditorChange| {
            typed.set(change.value.clone());
            cx.emit(FindReplaceEvent::Change(change.value.to_string()));
        })
        .h(move || text::CODE.line_height * rows(props.size.get()));
    view()
        .w_full()
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(color::card)
        .text_color(color::card_foreground)
        .overflow_hidden()
        .child(bar)
        .child(view().py(space::S3).child(body))
}
